// The WebRTC side: one data channel per guest, carrying the protocol's JSON lines.
// Lines are cut into frames (a data channel message has a size limit), and both ends send a
// ping every few seconds so that a vanished player is noticed in seconds rather than minutes.

import type { NetConfig } from '../../shared/online';

/** Characters per frame; well under the 64 KiB every WebRTC stack accepts. */
const FRAME_CHARS = 16_000;
const PING_EVERY_MS = 4000;
/** No frame at all for this long: the other side is gone. */
const SILENCE_MS = 15_000;
/** Waiting longer for more ICE candidates rarely finds a better path. */
const ICE_GATHERING_MS = 5000;
/** How long a TURN server may take to give an address when the player tries it out. */
const TURN_CHECK_MS = 12_000;

/** "M" a whole line, "C" a piece with more to come, "E" the last piece, "P" a ping. */
export function toFrames(line: string, size = FRAME_CHARS): string[] {
  if (line.length <= size) return [`M${line}`];
  const frames: string[] = [];
  for (let start = 0; start < line.length; start += size) {
    const last = start + size >= line.length;
    frames.push(`${last ? 'E' : 'C'}${line.slice(start, start + size)}`);
  }
  return frames;
}

/** Puts lines back together; returns the line a frame completes, if any. */
export class FrameJoiner {
  private parts: string[] = [];
  /** A peer sending endless "C" frames must not fill the memory. */
  constructor(private readonly maxChars = 4 * 1024 * 1024) {}

  push(frame: string): string | null {
    const kind = frame[0];
    const data = frame.slice(1);
    if (kind === 'M') {
      this.parts = [];
      return data;
    }
    if (kind === 'C' || kind === 'E') {
      this.parts.push(data);
      if (this.parts.reduce((sum, part) => sum + part.length, 0) > this.maxChars) {
        this.parts = [];
        throw new Error('line too long');
      }
      if (kind === 'C') return null;
      const line = this.parts.join('');
      this.parts = [];
      return line;
    }
    return null;
  }
}

/** A connection that carries whole lines: a WebRTC data channel, or the relay (relay.ts). */
export interface PeerChannel {
  onLine: (line: string) => void;
  /** Called once, whichever side closed. */
  onClose: () => void;
  send(line: string): void;
  close(): void;
}

/** A data channel that sends and receives whole lines. */
export class LineChannel implements PeerChannel {
  onLine: (line: string) => void = () => {};
  /** Called once, whichever side closed. */
  onClose: () => void = () => {};

  private readonly joiner = new FrameJoiner();
  private lastHeard = Date.now();
  private readonly timer: ReturnType<typeof setInterval>;
  private closed = false;

  constructor(
    private readonly pc: RTCPeerConnection,
    private readonly channel: RTCDataChannel,
  ) {
    channel.onmessage = (message) => {
      this.lastHeard = Date.now();
      if (typeof message.data !== 'string') return;
      let line: string | null;
      try {
        line = this.joiner.push(message.data);
      } catch {
        this.close();
        return;
      }
      if (line !== null) this.onLine(line);
    };
    channel.onclose = () => this.close();
    pc.onconnectionstatechange = () => {
      if (pc.connectionState === 'failed' || pc.connectionState === 'closed') this.close();
    };
    this.timer = setInterval(() => {
      if (Date.now() - this.lastHeard > SILENCE_MS) {
        this.close();
        return;
      }
      this.sendFrame('P');
    }, PING_EVERY_MS);
  }

  send(line: string): void {
    for (const frame of toFrames(line)) this.sendFrame(frame);
  }

  close(): void {
    if (this.closed) return;
    this.closed = true;
    clearInterval(this.timer);
    this.channel.close();
    this.pc.close();
    this.onClose();
  }

  private sendFrame(frame: string): void {
    if (this.channel.readyState !== 'open') return;
    try {
      this.channel.send(frame);
    } catch {
      this.close();
    }
  }
}

/** The servers WebRTC may use: STUN, and the TURN server the player entered. */
export function configuration({ ice, turn }: Pick<NetConfig, 'ice' | 'turn'>): RTCConfiguration {
  const iceServers: RTCIceServer[] = ice.length > 0 ? [{ urls: [...ice] }] : [];
  if (turn) iceServers.push({ urls: [...turn.urls], username: turn.username, credential: turn.credential });
  return { iceServers };
}

/** Whether the connection of `pc` goes through a TURN server, this side's or the other's. */
export async function throughTurn(pc: RTCPeerConnection): Promise<boolean> {
  const stats = await pc.getStats();
  let selected: string | undefined;
  stats.forEach((entry: { type: string; selectedCandidatePairId?: string }) => {
    if (entry.type === 'transport') selected = entry.selectedCandidatePairId ?? selected;
  });
  const pair =
    selected === undefined
      ? undefined
      : (stats.get(selected) as { localCandidateId?: string; remoteCandidateId?: string } | undefined);
  return [pair?.localCandidateId, pair?.remoteCandidateId].some(
    (id) => id !== undefined && (stats.get(id) as { candidateType?: string } | undefined)?.candidateType === 'relay',
  );
}

/** Asks a TURN server for an address. Rejects when it gives none, with the reason it gave. */
export async function checkTurn(turn: NonNullable<NetConfig['turn']>): Promise<void> {
  const pc = new RTCPeerConnection({ ...configuration({ ice: [], turn }), iceTransportPolicy: 'relay' });
  try {
    await new Promise<void>((resolve, reject) => {
      let reason = 'the TURN server did not answer';
      const timer = setTimeout(() => reject(new Error(reason)), TURN_CHECK_MS);
      const settle = (act: () => void): void => {
        clearTimeout(timer);
        act();
      };
      pc.addEventListener('icecandidate', (event) => {
        if (event.candidate?.type === 'relay') settle(resolve);
        // The end of the candidates, and none came.
        else if (event.candidate === null) settle(() => reject(new Error(reason)));
      });
      pc.addEventListener('icecandidateerror', (event) => {
        if (event.errorCode === 401) reason = 'the TURN server refused the name or the password';
        else if (event.errorCode < 700) reason = `the TURN server answered with error ${event.errorCode}`;
      });
      pc.createDataChannel('check');
      pc.createOffer()
        .then((offer) => pc.setLocalDescription(offer))
        .catch((error: unknown) => settle(() => reject(error instanceof Error ? error : new Error(String(error)))));
    });
  } finally {
    pc.close();
  }
}

/** Resolves once the candidates are gathered (or after a few seconds): the SDP then carries them all. */
function gathered(pc: RTCPeerConnection): Promise<void> {
  if (pc.iceGatheringState === 'complete') return Promise.resolve();
  return new Promise((resolve) => {
    const timer = setTimeout(done, ICE_GATHERING_MS);
    function done(): void {
      clearTimeout(timer);
      pc.removeEventListener('icegatheringstatechange', check);
      resolve();
    }
    function check(): void {
      if (pc.iceGatheringState === 'complete') done();
    }
    pc.addEventListener('icegatheringstatechange', check);
  });
}

function localSdp(pc: RTCPeerConnection): string {
  const sdp = pc.localDescription?.sdp;
  if (!sdp) throw new Error('WebRTC produced no session description');
  return sdp;
}

/**
 * Waits for a data channel to open; rejects when it does not within `timeoutMs`, or as soon as
 * WebRTC gives up on `pc` (every path between the two computers was tried).
 */
export function opened(channel: RTCDataChannel, timeoutMs: number, pc?: RTCPeerConnection): Promise<void> {
  if (channel.readyState === 'open') return Promise.resolve();
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => fail('the connection could not be set up'), timeoutMs);
    function fail(message: string): void {
      clearTimeout(timer);
      pc?.removeEventListener('connectionstatechange', check);
      reject(new Error(message));
    }
    function check(): void {
      if (pc?.connectionState === 'failed') fail('the connection could not be set up');
    }
    pc?.addEventListener('connectionstatechange', check);
    channel.addEventListener('open', () => {
      clearTimeout(timer);
      pc?.removeEventListener('connectionstatechange', check);
      resolve();
    });
    channel.addEventListener('close', () => fail('the connection was closed while setting up'));
  });
}

/** Guest side: a connection with its data channel and the offer to send. */
export async function makeOffer(
  config: NetConfig,
): Promise<{ pc: RTCPeerConnection; channel: RTCDataChannel; sdp: string }> {
  const pc = new RTCPeerConnection(configuration(config));
  const channel = pc.createDataChannel('game', { ordered: true });
  await pc.setLocalDescription(await pc.createOffer());
  await gathered(pc);
  return { pc, channel, sdp: localSdp(pc) };
}

export async function acceptAnswer(pc: RTCPeerConnection, sdp: string): Promise<void> {
  await pc.setRemoteDescription({ type: 'answer', sdp });
}

/** Host side: a connection answering `offer`; its data channel arrives through `channel`. */
export async function answerOffer(
  offer: string,
  config: NetConfig,
): Promise<{ pc: RTCPeerConnection; channel: Promise<RTCDataChannel>; sdp: string }> {
  const pc = new RTCPeerConnection(configuration(config));
  const channel = new Promise<RTCDataChannel>((resolve) => {
    pc.ondatachannel = (event) => resolve(event.channel);
  });
  await pc.setRemoteDescription({ type: 'offer', sdp: offer });
  await pc.setLocalDescription(await pc.createAnswer());
  await gathered(pc);
  return { pc, channel, sdp: localSdp(pc) };
}
