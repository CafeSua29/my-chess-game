// The keys and seals of accounts were made with Node's own crypto before the app came to phones. What
// it wrote then must open now, and the other way round: here Node's crypto stands on the other side.
import crypto from 'node:crypto';
import { describe, expect, it } from 'vitest';
import { canonical } from '../../shared/ladder';
import {
  exportKey,
  hash,
  importKey,
  newAccount,
  newMeeting,
  openBackup,
  openFrom,
  reachable,
  sealBackup,
  sealFor,
  sign,
  tagOf,
  toText,
  verify,
} from './keys';

const VALUE = { b: ['Cờ sương mù', 1.5, null], a: { z: true } };
const xOf = (key: crypto.KeyObject): string => (key.export({ format: 'jwk' }) as { x: string }).x;
const publicOf = (crv: 'Ed25519' | 'X25519', x: string): crypto.KeyObject =>
  crypto.createPublicKey({ key: { kty: 'OKP', crv, x }, format: 'jwk' });

function sealedByNode(key: Uint8Array, value: unknown): Buffer {
  const iv = crypto.randomBytes(12);
  const cipher = crypto.createCipheriv('aes-256-gcm', key, iv);
  return Buffer.concat([iv, cipher.update(JSON.stringify(value)), cipher.final(), cipher.getAuthTag()]);
}

function openedByNode(key: Uint8Array, bytes: Buffer): unknown {
  const decipher = crypto.createDecipheriv('aes-256-gcm', key, bytes.subarray(0, 12));
  decipher.setAuthTag(bytes.subarray(-16));
  return JSON.parse(Buffer.concat([decipher.update(bytes.subarray(12, -16)), decipher.final()]).toString());
}

describe('keys, against the crypto of Node', () => {
  it('reads and writes the same file of an account', () => {
    const { privateKey, publicKey } = crypto.generateKeyPairSync('ed25519');
    const file = privateKey.export({ format: 'der', type: 'pkcs8' }).toString('base64');
    const account = importKey(file);
    expect(account.player).toBe(xOf(publicKey));
    expect(exportKey(account)).toBe(file);

    const other = crypto.generateKeyPairSync('x25519').privateKey.export({ format: 'der', type: 'pkcs8' });
    for (const wrong of [other.toString('base64'), file.slice(0, -4), '', 'AAAA', 'không phải khóa'])
      expect(() => importKey(wrong)).toThrow();
  });

  it('signs and checks the same signatures', () => {
    const account = newAccount();
    const bytes = Buffer.from(`fog-chess ladder v1 result\n${canonical(VALUE)}`);
    const key = crypto.createPrivateKey({
      key: Buffer.from(exportKey(account), 'base64'),
      format: 'der',
      type: 'pkcs8',
    });
    // Ed25519 uses no random number: the same key signs the same text the same way.
    const signature = crypto.sign(null, bytes, key).toString('base64url');
    expect(sign(account, 'result', VALUE)).toBe(signature);
    expect(crypto.verify(null, bytes, publicOf('Ed25519', account.player), Buffer.from(signature, 'base64url'))).toBe(
      true,
    );
    expect(verify(account.player, 'result', VALUE, signature)).toBe(true);
    expect(verify(account.player, 'result', VALUE, toText(new Uint8Array(64)))).toBe(false);
    // A key of small order signs anything for everybody.
    expect(verify(toText(new Uint8Array(32)), 'result', VALUE, toText(new Uint8Array(64)))).toBe(false);
  });

  it('gives the same hashes and tags', () => {
    expect(hash(VALUE)).toBe(crypto.createHash('sha256').update(canonical(VALUE)).digest('hex'));
    const { player } = newAccount();
    const digest = crypto.createHash('sha256').update(`fog-chess player ${player}`).digest();
    const letters = '23456789ABCDEFGHJKLMNPQRSTUVWXYZ';
    expect(tagOf(player)).toBe([...digest.subarray(0, 6)].map((byte) => letters[byte % 32]).join(''));
  });

  it('talks to a search that seals with Node', () => {
    const own = newMeeting();
    const theirs = crypto.generateKeyPairSync('x25519');
    const their = xOf(theirs.publicKey);
    const shared = crypto.diffieHellman({
      privateKey: theirs.privateKey,
      publicKey: publicOf('X25519', own.publicKey),
    });
    const key = (from: string, to: string): Buffer =>
      Buffer.from(crypto.hkdfSync('sha256', shared, 'fog-chess meeting v1', `${from}>${to}`, 32));
    expect(openedByNode(key(own.publicKey, their), Buffer.from(sealFor(own, their, VALUE), 'base64url'))).toEqual(
      VALUE,
    );
    const text = sealedByNode(key(their, own.publicKey), VALUE).toString('base64url');
    expect(openFrom(own, their, text)).toEqual(VALUE);
    expect(openFrom(own, their, `${text}!`)).toBeNull();

    expect(reachable(own, their)).toBe(true);
    // Zero shares no secret with anybody.
    expect(reachable(own, toText(new Uint8Array(32)))).toBe(false);
  });

  it('opens a backup Node sealed, and seals one Node opens', async () => {
    const key = (password: string, salt: Uint8Array): Buffer =>
      crypto.scryptSync(password.normalize('NFKC'), salt, 32, { N: 32_768, r: 8, p: 1, maxmem: 64 * 1024 * 1024 });
    const salt = crypto.randomBytes(16);
    const old = `FOGCHESS1.${Buffer.concat([salt, sealedByNode(key('mật khẩu', salt), VALUE)]).toString('base64url')}`;
    expect(await openBackup('mật khẩu', old)).toEqual(VALUE);
    await expect(openBackup('mật khẩu khác', old)).rejects.toThrow('wrong password');
    for (const wrong of ['', 'FOGCHESS1.', 'FOGCHESS1.***', old.slice(1)])
      await expect(openBackup('mật khẩu', wrong)).rejects.toThrow('not a backup');

    const bytes = Buffer.from((await sealBackup('mật khẩu', VALUE)).slice('FOGCHESS1.'.length), 'base64url');
    expect(openedByNode(key('mật khẩu', bytes.subarray(0, 16)), bytes.subarray(16))).toEqual(VALUE);
  });
});
