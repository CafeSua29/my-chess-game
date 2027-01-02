// The hidden network window. It has no UI: main sends it commands and gets back what the
// connections bring. Hosting, it answers the offers of guests and relays their lines; joining,
// it makes the offer and relays the lines of the room. It never sees a game: only text lines.
// Lines go over a WebRTC connection, direct or through the TURN server a player entered; when that
// cannot be made, over the relay through the brokers (relay.ts).
import type { NetCommand, NetConfig, NetMessage, Via } from '../../shared/online';
import { Bus } from './bus';
import {
  LineChannel,
  type PeerChannel,
  acceptAnswer,
  answerOffer,
  checkTurn,
  makeOffer,
  opened,
  throughTurn,
} from './peer';
import { RelayChannel, relayKeyPair, relayKeys } from './relay';
import { type Signal, SignalLink, randomHex, roomKeys } from './signal';

/** How long a guest waits for the room's answer, re-sending its offer meanwhile. */
const ANSWER_TIMEOUT_MS = 20_000;
const RESEND_EVERY_MS = 3000;
/** Hosting: how long a guest's direct connection may take, from the answer on. */
const OPEN_TIMEOUT_MS = 20_000;
/** Joining: how long to try the direct connection before turning to the relay. */
const DIRECT_TIMEOUT_MS = 15_000;
/** Joining: how long the room may take to answer through the relay. */
const RELAY_OPEN_TIMEOUT_MS = 15_000;

interface Hosting {
  kind: 'host';
  link: SignalLink;
  peers: Map<number, PeerChannel>;
  /** The answer sent to each guest, sent again when the guest asks again. */
  answers: Map<string, Signal>;
  /** Guests whose answer is being made: an offer sent again meanwhile waits for it. */
  answering: Set<string>;
  /** Direct connections still being set up, by guest. */
  pending: Map<string, RTCPeerConnection>;
  /** The relay offered to each guest, opened when the guest turns to it. */
  relays: Map<string, RelayChannel>;
}

interface Joining {
  kind: 'guest';
  link?: SignalLink;
  pc?: RTCPeerConnection;
  channel?: PeerChannel;
}

type State = { kind: 'idle' } | Hosting | Joining;

let state: State = { kind: 'idle' };
/** Bumped on every host/join/close: work still running for an older one stops. */
let generation = 0;
let nextPeer = 1;

function post(message: NetMessage): void {
  window.net.send(message);
}

const bus = new Bus(post);

function errorText(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

function closeAll(): void {
  generation += 1;
  const current = state;
  state = { kind: 'idle' };
  if (current.kind === 'host') {
    current.link.onSignal = () => {};
    current.link.onDown = () => {};
    const channels: PeerChannel[] = [...current.peers.values(), ...current.relays.values()];
    for (const channel of channels) channel.onClose = () => {};
    for (const pc of current.pending.values()) pc.close();
    // A relay's goodbye goes through the link: close the link once they left.
    const goodbyes = channels.map((channel) => channel.close());
    void Promise.allSettled(goodbyes).then(() => current.link.close());
  } else if (current.kind === 'guest') {
    if (current.channel) {
      current.channel.onClose = () => {};
      const goodbye = current.channel.close();
      void Promise.resolve(goodbye).then(() => current.link?.close());
    } else {
      current.pc?.close();
      current.link?.close();
    }
  }
}

/** Hosting: a guest is connected, directly or through the relay. */
function addPeer(hosting: Hosting, channel: PeerChannel, mine: number): void {
  const peer = nextPeer;
  nextPeer += 1;
  hosting.peers.set(peer, channel);
  channel.onLine = (text) => post({ type: 'peer-line', peer, line: text });
  channel.onClose = () => {
    hosting.peers.delete(peer);
    if (mine === generation) post({ type: 'peer-closed', peer });
  };
  post({ type: 'peer-open', peer });
}

async function host(code: string, config: NetConfig): Promise<void> {
  closeAll();
  const mine = generation;
  let link: SignalLink;
  try {
    link = await SignalLink.open(config.signal, await roomKeys(code), 'h', true);
  } catch (error) {
    if (mine === generation) post({ type: 'failed', message: errorText(error) });
    return;
  }
  if (mine !== generation) {
    link.close();
    return;
  }
  const hosting: Hosting = {
    kind: 'host',
    link,
    peers: new Map(),
    answers: new Map(),
    answering: new Set(),
    pending: new Map(),
    relays: new Map(),
  };
  state = hosting;
  link.onDown = () => post({ type: 'failed', message: 'no signalling server answers any more' });
  link.onSignal = (signal) => {
    if (signal.t !== 'offer' || hosting.answering.has(signal.g)) return;
    const known = hosting.answers.get(signal.g);
    // The guest did not get the answer yet and asks again.
    if (known) void link.send(`g/${signal.g}`, { ...known, n: randomHex(8) });
    else void accept(hosting, signal, config, mine);
  };
  post({ type: 'listening' });
}

/**
 * Hosting: the relay offered to a guest. It listens before the answer goes out, so the guest's
 * first knock is heard; it opens only if the guest's direct connection fails.
 */
async function offerRelay(
  hosting: Hosting,
  guest: string,
  theirKey: string,
  mine: number,
): Promise<string | undefined> {
  try {
    const own = await relayKeyPair();
    const relay = new RelayChannel(await relayKeys(own.pair, theirKey, guest, 'host'), (payload) =>
      hosting.link.publish(`r/${guest}/g`, payload),
    );
    relay.onOpen = () => {
      hosting.relays.delete(guest);
      if (mine !== generation) return;
      // The guest gave up on the direct connection.
      hosting.pending.get(guest)?.close();
      hosting.pending.delete(guest);
      addPeer(hosting, relay, mine);
    };
    hosting.relays.set(guest, relay);
    await hosting.link.listen(`r/${guest}/h`, (payload) => void relay.receive(payload));
    return own.publicKey;
  } catch (error) {
    hosting.relays.delete(guest);
    console.warn(`no relay for a guest: ${errorText(error)}`);
    return undefined;
  }
}

async function accept(hosting: Hosting, offer: Signal, config: NetConfig, mine: number): Promise<void> {
  const guest = offer.g;
  hosting.answering.add(guest);
  let pc: RTCPeerConnection | undefined;
  try {
    const relayKey = offer.k === undefined ? undefined : await offerRelay(hosting, guest, offer.k, mine);
    // One of the two does not want its address known: an offer or an answer without one says so.
    if (config.hide || offer.sdp === '') {
      const answer: Signal = { t: 'answer', g: guest, n: randomHex(8), sdp: '', ...(relayKey ? { k: relayKey } : {}) };
      if (mine !== generation) return;
      hosting.answers.set(guest, answer);
      hosting.answering.delete(guest);
      await hosting.link.send(`g/${guest}`, answer);
      return;
    }
    const answered = await answerOffer(offer.sdp, config);
    pc = answered.pc;
    if (mine !== generation) {
      pc.close();
      return;
    }
    hosting.pending.set(guest, pc);
    const answer: Signal = {
      t: 'answer',
      g: guest,
      n: randomHex(8),
      sdp: answered.sdp,
      ...(relayKey ? { k: relayKey } : {}),
    };
    hosting.answers.set(guest, answer);
    hosting.answering.delete(guest);
    await hosting.link.send(`g/${guest}`, answer);
    const channel = await Promise.race([
      answered.channel,
      new Promise<never>((_, reject) =>
        setTimeout(() => reject(new Error('the guest did not open a channel')), OPEN_TIMEOUT_MS),
      ),
    ]);
    await opened(channel, OPEN_TIMEOUT_MS, pc);
    if (mine !== generation || hosting.pending.get(guest) !== pc) {
      pc.close();
      return;
    }
    hosting.pending.delete(guest);
    // Connected directly: the relay offered to this guest is not needed.
    const relay = hosting.relays.get(guest);
    hosting.relays.delete(guest);
    void relay?.close();
    addPeer(hosting, new LineChannel(pc, channel), mine);
  } catch (error) {
    hosting.answering.delete(guest);
    if (pc) {
      if (hosting.pending.get(guest) === pc) hosting.pending.delete(guest);
      pc.close();
    }
    console.warn(`a guest could not connect directly: ${errorText(error)}`);
  }
}

async function join(code: string, config: NetConfig): Promise<void> {
  closeAll();
  const mine = generation;
  const joining: Joining = { kind: 'guest' };
  state = joining;
  const guest = randomHex(8);
  let resend: ReturnType<typeof setInterval> | undefined;
  try {
    const link = await SignalLink.open(config.signal, await roomKeys(code), `g/${guest}`, false);
    joining.link = link;
    if (mine !== generation) {
      link.close();
      return;
    }
    const own = await relayKeyPair();
    const direct = config.hide ? null : await makeOffer(config);
    joining.pc = direct?.pc;
    if (mine !== generation) {
      direct?.pc.close();
      return;
    }
    const answer = new Promise<Signal>((resolve, reject) => {
      const timer = setTimeout(
        () =>
          reject(
            new Error('the room did not answer: check the code and that the other player still has the room open'),
          ),
        ANSWER_TIMEOUT_MS,
      );
      link.onSignal = (signal) => {
        if (signal.t !== 'answer' || signal.g !== guest) return;
        clearTimeout(timer);
        link.onSignal = () => {};
        resolve(signal);
      };
    });
    const offer = (): Promise<void> =>
      link.send('h', { t: 'offer', g: guest, n: randomHex(8), sdp: direct?.sdp ?? '', k: own.publicKey });
    await offer();
    resend = setInterval(() => void offer(), RESEND_EVERY_MS);
    const answered = await answer;
    clearInterval(resend);
    if (mine !== generation) return;

    let via: Via | undefined;
    if (direct && answered.sdp !== '') {
      try {
        await acceptAnswer(direct.pc, answered.sdp);
        await opened(direct.channel, DIRECT_TIMEOUT_MS, direct.pc);
        via = (await throughTurn(direct.pc).catch(() => false)) ? 'turn' : 'direct';
      } catch {
        via = undefined;
      }
    }
    if (mine !== generation) return;
    if (direct && via) {
      link.close();
      joining.link = undefined;
      const line = new LineChannel(direct.pc, direct.channel);
      joining.channel = line;
      line.onLine = (text) => post({ type: 'line', line: text });
      line.onClose = () => {
        if (mine === generation) post({ type: 'closed' });
      };
      post({ type: 'joined', via });
      return;
    }

    // No path between the two computers: the game goes through the brokers.
    direct?.pc.close();
    joining.pc = undefined;
    if (answered.k === undefined) throw new Error('no direct connection could be made between the two computers');
    const relay = new RelayChannel(await relayKeys(own.pair, answered.k, guest, 'guest'), (payload) =>
      link.publish(`r/${guest}/h`, payload),
    );
    joining.channel = relay;
    relay.onLine = (text) => post({ type: 'line', line: text });
    relay.onClose = () => {
      if (mine === generation) post({ type: 'closed' });
    };
    await link.listen(`r/${guest}/g`, (payload) => void relay.receive(payload));
    link.stayConnected();
    link.onDown = () => void relay.close();
    relay.start();
    let timer: ReturnType<typeof setTimeout> | undefined;
    try {
      await Promise.race([
        relay.opened,
        new Promise<never>((_, reject) => {
          timer = setTimeout(() => reject(new Error('timed out')), RELAY_OPEN_TIMEOUT_MS);
        }),
      ]);
    } catch {
      throw new Error('neither a direct connection nor the relay through the signalling server worked');
    } finally {
      clearTimeout(timer);
    }
    if (mine === generation) post({ type: 'joined', via: 'relay' });
  } catch (error) {
    clearInterval(resend);
    if (mine === generation) {
      closeAll();
      post({ type: 'failed', message: errorText(error) });
    }
  }
}

function send(peer: number | undefined, line: string): void {
  if (state.kind === 'host' && peer !== undefined) state.peers.get(peer)?.send(line);
  else if (state.kind === 'guest' && peer === undefined) state.channel?.send(line);
}

window.net.onCommand((command: NetCommand) => {
  switch (command.type) {
    case 'host':
      void host(command.code, command.config);
      break;
    case 'join':
      void join(command.code, command.config);
      break;
    case 'check-turn':
      checkTurn(command.turn).then(
        () => post({ type: 'turn-checked', ok: true }),
        (error: unknown) => post({ type: 'turn-checked', ok: false, message: errorText(error) }),
      );
      break;
    case 'send':
      send(command.peer, command.line);
      break;
    case 'close':
      closeAll();
      break;
    case 'bus':
      bus.set(command.urls, command.topics);
      break;
    case 'bus-publish':
      bus.publish(command.topic, command.text, command.retain);
      break;
  }
});
