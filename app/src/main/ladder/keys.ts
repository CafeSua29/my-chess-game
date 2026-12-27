// Keys of accounts (Ed25519, to sign) and of searches (X25519, to seal what two apps tell each
// other over the public brokers). Everything is Node's own crypto; private keys stay in main.
import crypto, { type KeyObject } from 'node:crypto';
import { canonical, isBytes, KEY_BYTES, readJson, SIGNATURE_BYTES } from '../../shared/ladder';

export const toText = (bytes: Uint8Array): string => Buffer.from(bytes).toString('base64url');
const fromText = (text: string): Buffer => Buffer.from(text, 'base64url');

const publicText = (key: KeyObject): string => (key.export({ format: 'jwk' }) as { x: string }).x;

export interface Account {
  /** The public key, base64url: who the player is. */
  player: string;
  key: KeyObject;
}

export function newAccount(): Account {
  const { privateKey, publicKey } = crypto.generateKeyPairSync('ed25519');
  return { player: publicText(publicKey), key: privateKey };
}

export function exportKey(account: Account): string {
  return account.key.export({ format: 'der', type: 'pkcs8' }).toString('base64');
}

export function importKey(text: string): Account {
  const key = crypto.createPrivateKey({ key: Buffer.from(text, 'base64'), format: 'der', type: 'pkcs8' });
  if (key.asymmetricKeyType !== 'ed25519') throw new Error('not the key of an account');
  return { player: publicText(crypto.createPublicKey(key)), key };
}

/** What a signature is for: one made for a contract is no good under a result. */
export type Purpose = 'seek' | 'contract' | 'result' | 'off' | 'card' | 'here' | 'invite' | 'friend';

const signedBytes = (purpose: Purpose, value: unknown): Buffer => Buffer.from(`fog-chess ladder v1 ${purpose}\n${canonical(value)}`);

export function sign(account: Account, purpose: Purpose, value: unknown): string {
  return toText(crypto.sign(null, signedBytes(purpose, value), account.key));
}

export function verify(player: string, purpose: Purpose, value: unknown, signature: string): boolean {
  if (!isBytes(player, KEY_BYTES) || !isBytes(signature, SIGNATURE_BYTES)) return false;
  try {
    const key = crypto.createPublicKey({ key: { kty: 'OKP', crv: 'Ed25519', x: player }, format: 'jwk' });
    return crypto.verify(null, signedBytes(purpose, value), key, fromText(signature));
  } catch {
    return false;
  }
}

export function hash(value: unknown): string {
  return crypto.createHash('sha256').update(canonical(value)).digest('hex');
}

const TAG_LETTERS = '23456789ABCDEFGHJKLMNPQRSTUVWXYZ';

/** Six characters that tell players of the same name apart. */
export function tagOf(player: string): string {
  const bytes = crypto.createHash('sha256').update(`fog-chess player ${player}`).digest();
  return Array.from(bytes.subarray(0, 6), (byte) => TAG_LETTERS[byte % TAG_LETTERS.length]).join('');
}

// ---------- between two searching apps ----------

export interface Meeting {
  /** The public key of this search, base64url. */
  publicKey: string;
  key: KeyObject;
}

export function newMeeting(): Meeting {
  const { privateKey, publicKey } = crypto.generateKeyPairSync('x25519');
  return { publicKey: publicText(publicKey), key: privateKey };
}

const IV_BYTES = 12;
const TAG_BYTES = 16;

/** The key for what `from` tells `to`: each direction has its own, so nothing can be sent back. */
function direction(own: Meeting, theirs: string, from: string, to: string): Buffer {
  const publicKey = crypto.createPublicKey({ key: { kty: 'OKP', crv: 'X25519', x: theirs }, format: 'jwk' });
  const shared = crypto.diffieHellman({ privateKey: own.key, publicKey });
  return Buffer.from(crypto.hkdfSync('sha256', shared, 'fog-chess meeting v1', `${from}>${to}`, 32));
}

/** Whether anything can be sealed for `theirs`: a few keys share no secret with anybody. */
export function reachable(own: Meeting, theirs: string): boolean {
  try {
    direction(own, theirs, own.publicKey, theirs);
    return true;
  } catch {
    return false;
  }
}

export function sealFor(own: Meeting, theirs: string, message: unknown): string {
  const iv = crypto.randomBytes(IV_BYTES);
  const cipher = crypto.createCipheriv('aes-256-gcm', direction(own, theirs, own.publicKey, theirs), iv);
  const sealed = Buffer.concat([cipher.update(JSON.stringify(message), 'utf8'), cipher.final()]);
  return toText(Buffer.concat([iv, sealed, cipher.getAuthTag()]));
}

/** What `theirs` told this search, or null when it was not sealed by that key for this one. */
export function openFrom(own: Meeting, theirs: string, text: string): unknown {
  try {
    const bytes = fromText(text);
    if (bytes.length <= IV_BYTES + TAG_BYTES) return null;
    const decipher = crypto.createDecipheriv('aes-256-gcm', direction(own, theirs, theirs, own.publicKey), bytes.subarray(0, IV_BYTES));
    decipher.setAuthTag(bytes.subarray(bytes.length - TAG_BYTES));
    const plain = Buffer.concat([decipher.update(bytes.subarray(IV_BYTES, bytes.length - TAG_BYTES)), decipher.final()]);
    return readJson(plain.toString('utf8')) ?? null;
  } catch {
    return null;
  }
}

// ---------- a backup sealed with a password ----------

const BACKUP_MARK = 'FOGCHESS1.';
const SCRYPT = { N: 32_768, r: 8, p: 1, maxmem: 64 * 1024 * 1024 } as const;
const SALT_BYTES = 16;
/** Longer than any backup this app writes. */
const MAX_BACKUP = 256 * 1024;

const passwordKey = (password: string, salt: Uint8Array): Promise<Buffer> =>
  new Promise((resolve, reject) => {
    crypto.scrypt(password.normalize('NFKC'), salt, 32, SCRYPT, (error, key) => (error ? reject(error) : resolve(key)));
  });

export async function sealBackup(password: string, content: unknown): Promise<string> {
  const salt = crypto.randomBytes(SALT_BYTES);
  const iv = crypto.randomBytes(IV_BYTES);
  const cipher = crypto.createCipheriv('aes-256-gcm', await passwordKey(password, salt), iv);
  const sealed = Buffer.concat([cipher.update(JSON.stringify(content), 'utf8'), cipher.final()]);
  return BACKUP_MARK + toText(Buffer.concat([salt, iv, sealed, cipher.getAuthTag()]));
}

/** The content of a backup. Rejects with "not a backup" or "wrong password". */
export async function openBackup(password: string, text: string): Promise<unknown> {
  const compact = text.replace(/\s+/g, '');
  if (!compact.startsWith(BACKUP_MARK) || compact.length > MAX_BACKUP) throw new Error('not a backup');
  const bytes = fromText(compact.slice(BACKUP_MARK.length));
  const head = SALT_BYTES + IV_BYTES;
  if (bytes.length <= head + TAG_BYTES) throw new Error('not a backup');
  const decipher = crypto.createDecipheriv('aes-256-gcm', await passwordKey(password, bytes.subarray(0, SALT_BYTES)), bytes.subarray(SALT_BYTES, head));
  decipher.setAuthTag(bytes.subarray(bytes.length - TAG_BYTES));
  try {
    const plain = Buffer.concat([decipher.update(bytes.subarray(head, bytes.length - TAG_BYTES)), decipher.final()]);
    return JSON.parse(plain.toString('utf8')) as unknown;
  } catch {
    throw new Error('wrong password');
  }
}
