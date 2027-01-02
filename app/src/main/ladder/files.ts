// Where the account and the players met are kept, and how the private key is sealed.
import fs from 'node:fs';
import path from 'node:path';
import { safeStorage } from 'electron';
import type { SecretBox, Store } from './book';

/** A JSON file, written whole beside the old one and then put in its place. */
export function fileStore(file: string): Store {
  return {
    load: () => {
      let text: string;
      try {
        text = fs.readFileSync(file, 'utf8');
      } catch {
        return undefined;
      }
      try {
        return JSON.parse(text) as unknown;
      } catch {
        // Kept for whoever wants to rescue it; the app goes on without.
        fs.renameSync(file, `${file}.broken`);
        return undefined;
      }
    },
    save: (value) => {
      if (value === null) {
        fs.rmSync(file, { force: true });
        return;
      }
      fs.mkdirSync(path.dirname(file), { recursive: true });
      fs.writeFileSync(`${file}.new`, JSON.stringify(value));
      fs.renameSync(`${file}.new`, file);
    },
  };
}

/** The system's own safe (DPAPI, the keychain, libsecret), so that a copied file is worth nothing. */
export const systemBox: SecretBox = {
  seal: async (text) => {
    if (!(await safeStorage.isAsyncEncryptionAvailable())) return { text, sealed: false };
    return { text: (await safeStorage.encryptStringAsync(text)).toString('base64'), sealed: true };
  },
  open: async (text, sealed) =>
    sealed ? (await safeStorage.decryptStringAsync(Buffer.from(text, 'base64'))).result : text,
};
