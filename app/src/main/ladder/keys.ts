// Keys of accounts (Ed25519, to sign) and of searches (X25519, to seal what two apps tell each
// other over the public brokers). In JavaScript (noble), because the apps for phones run this same
// code in a page, which has no crypto of Node; private keys never reach the game window.
import { gcm } from '@noble/ciphers/aes.js';
import { ed25519, x25519 } from '@noble/curves/ed25519.js';
import { hkdf } from '@noble/hashes/hkdf.js';
import { scryptAsync } from '@noble/hashes/scrypt.js';
import { sha256 } from '@noble/hashes/sha2.js';
import { bytesToHex, concatBytes, utf8ToBytes } from '@noble/hashes/utils.js';
import { canonical, isBytes, KEY_BYTES, readJson, SIGNATURE_BYTES } from '../../shared/ladder';

const toBase64 = (bytes: Uint8Array): string => btoa(Array.from(bytes, (byte) => String.fromCharCode(byte)).join(''));
const fromBase64 = (text: string): Uint8Array => Uint8Array.from(atob(text), (letter) => letter.charCodeAt(0));

export const toText = (bytes: Uint8Array): string =>
  toBase64(bytes).replaceAll('+', '-').replaceAll('/', '_').replaceAll('=', '');
/** Throws when `text` is no base64url. */
const fromText = (text: string): Uint8Array => fromBase64(text.replaceAll('-', '+').replaceAll('_', '/'));
const randomBytes = (count: number): Uint8Array => crypto.getRandomValues(new Uint8Array(count));

export interface Account {
  /** The public key, base64url: who the player is. */
  player: string;
  /** The private key (its 32 bytes of RFC 8032). */
  secret: Uint8Array;
}

const accountOf = (secret: Uint8Array): Account => ({ player: toText(ed25519.getPublicKey(secret)), secret });

export function newAccount(): Account {
  return accountOf(ed25519.utils.randomSecretKey());
}

/** What stands before the 32 bytes of an Ed25519 key in PKCS #8, DER (RFC 8410): how it is kept in files. */
const PKCS8 = Uint8Array.from([0x30, 0x2e, 2, 1, 0, 0x30, 5, 6, 3, 0x2b, 0x65, 0x70, 4, 0x22, 4, 0x20]);

export function exportKey(account: Account): string {
  return toBase64(concatBytes(PKCS8, account.secret));
}

export function importKey(text: string): Account {
  const der = fromBase64(text);
  if (der.length !== PKCS8.length + KEY_BYTES || PKCS8.some((byte, index) => der[index] !== byte))
    throw new Error('not the key of an account');
  return accountOf(der.slice(PKCS8.length));
}

/** What a signature is for: one made for a contract is no good under a result. */
export type Purpose = 'seek' | 'contract' | 'result' | 'off' | 'card' | 'here' | 'invite' | 'friend';

const signedBytes = (purpose: Purpose, value: unknown): Uint8Array =>
  utf8ToBytes(`fog-chess ladder v1 ${purpose}\n${canonical(value)}`);

export function sign(account: Account, purpose: Purpose, value: unknown): string {
  return toText(ed25519.sign(signedBytes(purpose, value), account.secret));
}

export function verify(player: string, purpose: Purpose, value: unknown, signature: string): boolean {
  if (!isBytes(player, KEY_BYTES) || !isBytes(signature, SIGNATURE_BYTES)) return false;
  try {
    // As RFC 8032 has it, without the leniency of ZIP 215.
    return ed25519.verify(fromText(signature), signedBytes(purpose, value), fromText(player), { zip215: false });
  } catch {
    return false;
  }
}

export function hash(value: unknown): string {
  return bytesToHex(sha256(utf8ToBytes(canonical(value))));
}

const TAG_LETTERS = '23456789ABCDEFGHJKLMNPQRSTUVWXYZ';

/** Six characters that tell players of the same name apart. */
export function tagOf(player: string): string {
  const bytes = sha256(utf8ToBytes(`fog-chess player ${player}`));
  return Array.from(bytes.subarray(0, 6), (byte) => TAG_LETTERS[byte % TAG_LETTERS.length]).join('');
}

// ---------- between two searching apps ----------

export interface Meeting {
  /** The public key of this search, base64url. */
  publicKey: string;
  secret: Uint8Array;
}

export function newMeeting(): Meeting {
  const { secretKey, publicKey } = x25519.keygen();
  return { publicKey: toText(publicKey), secret: secretKey };
}

const IV_BYTES = 12;
const TAG_BYTES = 16;

/** The key for what `from` tells `to`: each direction has its own, so nothing can be sent back. */
function direction(own: Meeting, theirs: string, from: string, to: string): Uint8Array {
  // Throws for a key that shares no secret with anybody.
  const shared = x25519.getSharedSecret(own.secret, fromText(theirs));
  return hkdf(sha256, shared, utf8ToBytes('fog-chess meeting v1'), utf8ToBytes(`${from}>${to}`), 32);
}

/** The AES-256-GCM text of `value` with its tag, after the random number it was sealed with. */
function sealed(key: Uint8Array, value: unknown): Uint8Array {
  const iv = randomBytes(IV_BYTES);
  return concatBytes(iv, gcm(key, iv).encrypt(utf8ToBytes(JSON.stringify(value))));
}

/** What `sealed` made. Throws when it was not made with this key. */
function opened(key: Uint8Array, bytes: Uint8Array): string {
  const plain = gcm(key, bytes.subarray(0, IV_BYTES)).decrypt(bytes.subarray(IV_BYTES));
  return new TextDecoder().decode(plain);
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
  return toText(sealed(direction(own, theirs, own.publicKey, theirs), message));
}

/** What `theirs` told this search, or null when it was not sealed by that key for this one. */
export function openFrom(own: Meeting, theirs: string, text: string): unknown {
  try {
    const bytes = fromText(text);
    if (bytes.length <= IV_BYTES + TAG_BYTES) return null;
    return readJson(opened(direction(own, theirs, theirs, own.publicKey), bytes)) ?? null;
  } catch {
    return null;
  }
}

// ---------- a backup sealed with a password ----------

const BACKUP_MARK = 'FOGCHESS1.';
const SCRYPT = { N: 32_768, r: 8, p: 1, dkLen: 32 } as const;
const SALT_BYTES = 16;
/** Longer than any backup this app writes. */
const MAX_BACKUP = 256 * 1024;

const passwordKey = (password: string, salt: Uint8Array): Promise<Uint8Array> =>
  scryptAsync(utf8ToBytes(password.normalize('NFKC')), salt, SCRYPT);

export async function sealBackup(password: string, content: unknown): Promise<string> {
  const salt = randomBytes(SALT_BYTES);
  return BACKUP_MARK + toText(concatBytes(salt, sealed(await passwordKey(password, salt), content)));
}

/** The bytes of a backup: its salt and what `sealed` made. */
function backupBytes(text: string): Uint8Array {
  const compact = text.replace(/\s+/g, '');
  if (!compact.startsWith(BACKUP_MARK) || compact.length > MAX_BACKUP) throw new Error('not a backup');
  let bytes: Uint8Array;
  try {
    bytes = fromText(compact.slice(BACKUP_MARK.length));
  } catch {
    throw new Error('not a backup');
  }
  if (bytes.length <= SALT_BYTES + IV_BYTES + TAG_BYTES) throw new Error('not a backup');
  return bytes;
}

/** The content of a backup. Rejects with "not a backup" or "wrong password". */
export async function openBackup(password: string, text: string): Promise<unknown> {
  const bytes = backupBytes(text);
  const key = await passwordKey(password, bytes.subarray(0, SALT_BYTES));
  try {
    return JSON.parse(opened(key, bytes.subarray(SALT_BYTES))) as unknown;
  } catch {
    throw new Error('wrong password');
  }
}
