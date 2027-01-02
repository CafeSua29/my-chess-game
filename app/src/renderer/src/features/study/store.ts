// Where the opening books and the game records are kept (roadmap 47): a database of the window, since
// they may be thousands and the local storage holds a few megabytes. Nothing is sent anywhere.
import { type StudyDoc, type StudyHead, headOf, readDoc } from '../../shared/lib/study';

const NAME = 'fog-chess';
const HEADS = 'heads';
const DOCS = 'docs';

let opened: Promise<IDBDatabase> | null = null;

function open(): Promise<IDBDatabase> {
  opened ??= new Promise((resolve, reject) => {
    const request = indexedDB.open(NAME, 1);
    request.onupgradeneeded = () => {
      // Lists only need the heads; the moves are read when a document is opened.
      request.result.createObjectStore(HEADS, { keyPath: 'id' });
      request.result.createObjectStore(DOCS, { keyPath: 'id' });
    };
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => {
      opened = null;
      reject(request.error ?? new Error('the database could not be opened'));
    };
  });
  return opened;
}

const answer = <T>(request: IDBRequest<T>): Promise<T> =>
  new Promise((resolve, reject) => {
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error ?? new Error('the database did not answer'));
  });

async function change(work: (heads: IDBObjectStore, docs: IDBObjectStore) => void): Promise<void> {
  const transaction = (await open()).transaction([HEADS, DOCS], 'readwrite');
  work(transaction.objectStore(HEADS), transaction.objectStore(DOCS));
  await new Promise<void>((resolve, reject) => {
    transaction.oncomplete = () => resolve();
    const failed = (): void => reject(transaction.error ?? new Error('the change was not written'));
    transaction.onabort = failed;
    transaction.onerror = failed;
  });
}

/** Every document of a kind without its moves, the one changed last first. */
export async function listDocs(kind: StudyDoc['kind']): Promise<StudyHead[]> {
  const heads = await answer<StudyHead[]>((await open()).transaction(HEADS).objectStore(HEADS).getAll());
  return heads
    .filter((head) => head.kind === kind)
    .sort((a, b) => b.updated - a.updated || a.name.localeCompare(b.name));
}

export async function loadDoc(id: string): Promise<StudyDoc | null> {
  const kept: unknown = await answer((await open()).transaction(DOCS).objectStore(DOCS).get(id));
  const doc = readDoc(kept);
  return doc && { id, ...doc };
}

/** Keeps the documents, each in the place of the one with its id. */
export async function saveDocs(list: readonly StudyDoc[]): Promise<void> {
  await change((heads, docs) => {
    for (const doc of list) {
      heads.put(headOf(doc));
      docs.put(doc);
    }
  });
}

export async function dropDocs(ids: readonly string[]): Promise<void> {
  await change((heads, docs) => {
    for (const id of ids) {
      heads.delete(id);
      docs.delete(id);
    }
  });
}
