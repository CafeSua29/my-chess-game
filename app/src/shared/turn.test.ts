import { describe, expect, it } from 'vitest';
import { isTurnServer, turnState, turnUrls } from './turn';

describe('TURN servers', () => {
  it('reads addresses with and without a scheme, and tries both transports unless one is given', () => {
    expect(turnUrls('turn.example.com:3478')).toEqual([
      'turn:turn.example.com:3478?transport=udp',
      'turn:turn.example.com:3478?transport=tcp',
    ]);
    expect(turnUrls('turn:10.0.0.1?transport=TCP')).toEqual(['turn:10.0.0.1?transport=tcp']);
    expect(turnUrls('turns:turn.example.com:443, turn:[::1]:3478?transport=udp')).toEqual([
      'turns:turn.example.com:443?transport=tcp',
      'turn:[::1]:3478?transport=udp',
    ]);
  });

  it('refuses what is not an address', () => {
    for (const text of [
      '',
      '  ',
      'https://turn.example.com',
      'turn:',
      'turn:a b!',
      'turn:host:99999',
      'turn:host:0',
      'stun:host:3478',
      'a,b,c,d,e',
    ]) {
      expect(turnUrls(text), text).toBeNull();
    }
  });

  it('needs an account to go with the address', () => {
    expect(turnState({ url: ' ', username: '', credential: '' })).toBe('none');
    expect(turnState({ url: 'ftp://x', username: 'a', credential: 'b' })).toBe('bad-address');
    expect(turnState({ url: 'host', username: 'a', credential: '' })).toBe('no-account');
    expect(turnState({ url: 'host', username: 'a', credential: 'b' })).toBe('ready');
  });

  it('only lets a complete server through from the game window', () => {
    expect(isTurnServer({ url: 'host', username: 'a', credential: 'b' })).toBe(true);
    expect(isTurnServer({ url: 'host', username: 'a' })).toBe(false);
    expect(isTurnServer({ url: '', username: 'a', credential: 'b' })).toBe(false);
    expect(isTurnServer({ url: 'host', username: 'a', credential: 'b'.repeat(600) })).toBe(false);
    expect(isTurnServer(null)).toBe(false);
  });
});
