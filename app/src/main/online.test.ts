import { describe, expect, it, vi } from 'vitest';
import type { AppEvent, NetCommand } from '../shared/online';
import type { Request, Response } from '../shared/protocol/index';
import type { HostClient } from './host';
import { Online, isOnlineCommand, netConfig, parseGuestLine } from './online';

/** An Online layer over a fake host and a fake network window that record what they get. */
function setUp() {
  const forwarded: { peer: number; id: number; req: unknown }[] = [];
  const requests: Request[] = [];
  const host = {
    forward: (peer: number, id: number, req: unknown) => forwarded.push({ peer, id, req }),
    request: async (req: Request): Promise<Response> => {
      requests.push(req);
      return { type: 'Done' };
    },
  } as unknown as HostClient;
  const sent: NetCommand[] = [];
  const events: AppEvent[] = [];
  const layer = new Online(
    host,
    { send: (command) => sent.push(command) },
    (event) => events.push(event),
    () => ({ signal: ['ws://test'], ice: [] }),
  );
  return { layer, forwarded, requests, sent, events };
}

describe('guest lines', () => {
  it('accepts a request with a 32-bit id, and nothing else', () => {
    expect(parseGuestLine('{"id":3,"req":{"type":"GetView"}}')).toEqual({ id: 3, req: { type: 'GetView' } });
    expect(parseGuestLine('{"id":0,"req":{"type":"GetView"}}')).toBeNull();
    expect(parseGuestLine('{"id":4294967296,"req":{"type":"GetView"}}')).toBeNull();
    expect(parseGuestLine('{"id":1.5,"req":{"type":"GetView"}}')).toBeNull();
    expect(parseGuestLine('{"id":1,"req":"GetView"}')).toBeNull();
    expect(parseGuestLine('not json')).toBeNull();
    expect(parseGuestLine(`{"id":1,"req":{"type":"${'x'.repeat(1024 * 1024)}"}}`)).toBeNull();
  });

  it('checks the commands of the game window', () => {
    expect(isOnlineCommand({ type: 'host' })).toBe(true);
    expect(isOnlineCommand({ type: 'join', code: 'ABCDEF' })).toBe(true);
    expect(isOnlineCommand({ type: 'join' })).toBe(false);
    expect(isOnlineCommand({ type: 'send', line: '{}' })).toBe(false);
    const turn = { url: 'turn.example.com', username: 'a', credential: 'b' };
    expect(isOnlineCommand({ type: 'host', turn })).toBe(true);
    expect(isOnlineCommand({ type: 'join', code: 'ABCDEF', turn: { ...turn, credential: '' } })).toBe(false);
    expect(isOnlineCommand({ type: 'check-turn', turn })).toBe(true);
    expect(isOnlineCommand({ type: 'check-turn' })).toBe(false);
    expect(isOnlineCommand(null)).toBe(false);
  });

  it('reads the brokers and STUN servers from the environment', () => {
    expect(netConfig({}).signal[0]).toMatch(/^wss:\/\//);
    expect(netConfig({}).ice.length).toBeGreaterThan(0);
    expect(netConfig({ FOG_CHESS_SIGNAL_URLS: 'ws://127.0.0.1:1, ws://127.0.0.1:2', FOG_CHESS_ICE: 'none' })).toEqual({
      signal: ['ws://127.0.0.1:1', 'ws://127.0.0.1:2'],
      ice: [],
    });
  });
});

describe('hosting', () => {
  it('opens a room with a fresh code and relays guests by the number it gave them', async () => {
    const { layer, forwarded, requests, sent } = setUp();
    const opening = layer.command({ type: 'host' });
    const start = sent.find((command) => command.type === 'host');
    expect(start?.type === 'host' && /^[2-9A-Z]{6}$/.test(start.code)).toBe(true);
    layer.onNetMessage({ type: 'listening' });
    const reply = await opening;
    expect(reply.ok && reply.code === (start?.type === 'host' ? start.code : '')).toBe(true);

    layer.onNetMessage({ type: 'peer-open', peer: 3 });
    // The guest cannot choose its peer number: main sets it.
    layer.onNetMessage({ type: 'peer-line', peer: 3, line: '{"id":5,"req":{"type":"GetView"},"peer":99}' });
    expect(forwarded).toEqual([{ peer: 3, id: 5, req: { type: 'GetView' } }]);

    // A line of an unknown peer is dropped; a broken one gets an error back.
    layer.onNetMessage({ type: 'peer-line', peer: 4, line: '{"id":6,"req":{"type":"GetView"}}' });
    expect(forwarded).toHaveLength(1);
    sent.length = 0;
    layer.onNetMessage({ type: 'peer-line', peer: 3, line: 'garbage' });
    expect(sent).toEqual([
      { type: 'send', peer: 3, line: '{"id":0,"res":{"type":"Error","message":"invalid request line"}}' },
    ]);

    // The host's lines for a peer go to that peer only.
    sent.length = 0;
    layer.onHostPeerLine(3, '{"id":5,"res":{"type":"Done"}}');
    layer.onHostPeerLine(4, '{"id":6,"res":{"type":"Done"}}');
    expect(sent).toEqual([{ type: 'send', peer: 3, line: '{"id":5,"res":{"type":"Done"}}' }]);

    // A guest that goes away is reported to the host.
    layer.onNetMessage({ type: 'peer-closed', peer: 3 });
    expect(requests).toEqual([{ type: 'PeerLeft', peer: 3 }]);
  });

  it('reports a room no broker carries', async () => {
    const { layer, events } = setUp();
    const opening = layer.command({ type: 'host' });
    layer.onNetMessage({ type: 'failed', message: 'no signalling server answered' });
    expect(await opening).toEqual({ ok: false, message: 'no signalling server answered' });
    // Later failures, while hosting, become events.
    const again = layer.command({ type: 'host' });
    layer.onNetMessage({ type: 'listening' });
    await again;
    layer.onNetMessage({ type: 'failed', message: 'no signalling server answers any more' });
    expect(events).toEqual([{ type: 'unreachable', message: 'no signalling server answers any more' }]);
  });

  it('closes the room when the host process stops', async () => {
    const { layer, events, sent } = setUp();
    const opening = layer.command({ type: 'host' });
    layer.onNetMessage({ type: 'listening' });
    await opening;
    layer.onHostGone();
    expect(events).toEqual([{ type: 'host', event: { type: 'Closed', reason: 'the chess host stopped' } }]);
    expect(sent.at(-1)).toEqual({ type: 'close' });
  });
});

describe('joining', () => {
  it('connects with the typed code, then carries requests, replies and events', async () => {
    const { layer, sent, events } = setUp();
    expect(await layer.command({ type: 'join', code: 'nope' })).toEqual({ ok: false, message: 'invalid room code' });
    expect(await layer.remoteRequest({ type: 'GetView' })).toEqual({
      type: 'Error',
      message: 'not connected to a room',
    });

    const joining = layer.command({ type: 'join', code: 'k7p-2qx' });
    expect(sent.at(-1)).toEqual({ type: 'join', code: 'K7P2QX', config: { signal: ['ws://test'], ice: [] } });
    layer.onNetMessage({ type: 'joined', via: 'direct' });
    expect(await joining).toEqual({ ok: true, via: 'direct' });

    const asked = layer.remoteRequest({ type: 'JoinRoom', name: 'Bob' });
    const line = sent.at(-1);
    expect(line?.type === 'send' && line.peer === undefined).toBe(true);
    const { id } = JSON.parse(line?.type === 'send' ? line.line : '{}') as { id: number };
    layer.onNetMessage({ type: 'line', line: JSON.stringify({ id, res: { type: 'Done' } }) });
    expect(await asked).toEqual({ type: 'Done' });

    layer.onNetMessage({ type: 'line', line: '{"event":{"type":"Closed","reason":"the room was closed"}}' });
    expect(events).toEqual([{ type: 'remote', event: { type: 'Closed', reason: 'the room was closed' } }]);
  });

  it('tells the game window when the room is reached through the relay', async () => {
    const { layer, sent } = setUp();
    const joining = layer.command({ type: 'join', code: 'K7P2QX' });
    layer.onNetMessage({ type: 'joined', via: 'relay' });
    expect(await joining).toEqual({ ok: true, via: 'relay' });
    // Requests go the same way whatever carries them.
    void layer.remoteRequest({ type: 'GetView' });
    expect(sent.at(-1)?.type).toBe('send');
  });

  it('fails waiting requests when the connection drops', async () => {
    vi.useFakeTimers();
    try {
      const { layer, events } = setUp();
      const joining = layer.command({ type: 'join', code: 'K7P2QX' });
      layer.onNetMessage({ type: 'joined', via: 'direct' });
      await joining;
      const asked = layer.remoteRequest({ type: 'GetView' });
      layer.onNetMessage({ type: 'closed' });
      expect(await asked).toEqual({ type: 'Error', message: 'the connection to the room was lost' });
      expect(events).toEqual([{ type: 'disconnected' }]);
    } finally {
      vi.useRealTimers();
    }
  });
});

describe('a TURN server of the player', () => {
  const turn = { url: 'turn.example.com:3478', username: ' an ', credential: 'secret' };
  const sentAs = {
    urls: ['turn:turn.example.com:3478?transport=udp', 'turn:turn.example.com:3478?transport=tcp'],
    username: 'an',
    credential: 'secret',
  };

  it('goes along with the room that is opened or joined, and never to the host process', async () => {
    const { layer, sent, requests } = setUp();
    void layer.command({ type: 'host', turn });
    expect(sent.at(-1)).toMatchObject({ type: 'host', config: { signal: ['ws://test'], ice: [], turn: sentAs } });
    void layer.command({ type: 'join', code: 'K7P2QX', turn });
    expect(sent.at(-1)).toMatchObject({ type: 'join', config: { turn: sentAs } });
    void layer.command({ type: 'join', code: 'K7P2QX' });
    const last = sent.at(-1);
    expect(last?.type === 'join' && last.config.turn).toBeUndefined();
    expect(requests).toEqual([]);
  });

  it('is tried out without touching the room that is open', async () => {
    const { layer, sent, events } = setUp();
    const opening = layer.command({ type: 'host' });
    layer.onNetMessage({ type: 'listening' });
    await opening;
    const checking = layer.command({ type: 'check-turn', turn });
    expect(sent.at(-1)).toEqual({ type: 'check-turn', turn: sentAs });
    // The brokers going away meanwhile is about the room, not about the server.
    layer.onNetMessage({ type: 'failed', message: 'no signalling server answers any more' });
    expect(events).toEqual([{ type: 'unreachable', message: 'no signalling server answers any more' }]);
    layer.onNetMessage({
      type: 'turn-checked',
      ok: false,
      message: 'the TURN server refused the name or the password',
    });
    expect(await checking).toEqual({ ok: false, message: 'the TURN server refused the name or the password' });

    const again = layer.command({ type: 'check-turn', turn });
    expect(await layer.command({ type: 'check-turn', turn })).toEqual({ ok: false, message: 'busy' });
    layer.onNetMessage({ type: 'turn-checked', ok: true });
    expect(await again).toEqual({ ok: true });
  });
});
