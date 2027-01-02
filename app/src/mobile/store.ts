// Where the account is kept on a phone: files of the app, read once at the start. (The storage of the
// page is not for something that must not get lost: iOS may clear it when room runs out.)
import type { SecretBox, Store } from '../main/ladder/book';
import { native } from './native';

/** The JSON file `name`. */
export async function phoneStore(name: string): Promise<Store> {
  const { text } = await native.readFile({ name });
  let value: unknown;
  if (text !== undefined) {
    try {
      value = JSON.parse(text);
    } catch {
      // Kept for whoever wants to rescue it; the app goes on without.
      await native.writeFile({ name: `${name}.broken`, text });
    }
  }
  return {
    load: () => value,
    save: (next) => {
      value = next ?? undefined;
      const written = next === null ? { name } : { name, text: JSON.stringify(next) };
      native.writeFile(written).catch((error) => console.error(`${name} was not saved:`, error));
    },
  };
}

/** No box of its own: other apps cannot read the files of this one, and backups leave them out. */
export const openBox: SecretBox = {
  seal: async (text) => ({ text, sealed: false }),
  open: async (text) => text,
};
