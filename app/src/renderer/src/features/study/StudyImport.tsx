// Reading games and books into the study room (roadmap 47): a text or files, PGN of any number of games,
// the JSON of this app, or the files of the Chinese xiangqi programs (roadmap 49).
import { useState } from 'react';
import type { GameRecord } from '../../../../shared/protocol/index';
import { readBoardFile } from './boardFiles';
import { strings } from '../../shared/i18n/strings';
import {
  type StudyDoc,
  type StudyVariant,
  docOfRecord,
  mergeTrees,
  readStudyJson,
  recordBatches,
} from '../../shared/lib/study';
import { ask } from '../../shared/lib/transport';

/** The most that is read at once, in bytes. */
const MAX_FILE = 40_000_000;

interface StudyImportProps {
  kind: StudyDoc['kind'];
  /** What a game is that does not say so itself. */
  variant: StudyVariant;
  onDone: (docs: StudyDoc[], said: { text: string; bad?: boolean }) => void;
}

/** The games of some texts. A book is one tree: the games of its files become the lines of it. */
async function readTexts(
  texts: readonly string[],
  kind: StudyDoc['kind'],
  variant: StudyVariant,
  onPart: (done: number, total: number) => void,
): Promise<{ docs: StudyDoc[]; problems: string[] } | string> {
  const now = Date.now();
  const kept: StudyDoc[] = [];
  const parts: string[] = [];
  for (const text of texts) {
    const own = readStudyJson(text);
    if (own) kept.push(...own.map((doc) => ({ ...doc, id: '', kind })));
    else parts.push(...recordBatches(text));
  }
  const records: GameRecord[] = [];
  for (const [index, part] of parts.entries()) {
    onPart(index + 1, parts.length);
    const res = await ask({ type: 'ReadRecords', text: part, variant });
    if (res.type !== 'Records') return res.type === 'Error' ? res.message : strings.errorUnexpectedReply;
    records.push(...res.records);
  }
  const problems = records.flatMap((record) => (record.problem ? [record.problem] : []));
  const read = records
    .filter((record) => record.nodes.length > 0)
    .map((record) => docOfRecord(record, kind, strings.gamesUnnamed, '', now));
  // The newest first, in the order they came in.
  const docs = [...kept, ...read].map((doc, index) => ({ ...doc, id: crypto.randomUUID(), updated: now - index }));
  if (kind === 'game' || kept.length > 0 || docs.length < 2) return { docs, problems };
  const [first, ...others] = docs;
  const same = others.filter((doc) => doc.variant === first.variant && doc.fen === first.fen);
  const book = same.reduce((before, doc) => ({ ...before, nodes: mergeTrees(before.nodes, doc.nodes) }), first);
  return { docs: [book, ...others.filter((doc) => !same.includes(doc))], problems };
}

export function StudyImport({ kind, variant, onDone }: StudyImportProps) {
  const [text, setText] = useState('');
  const [busy, setBusy] = useState<{ done: number; total: number } | null>(null);
  /** `bad`: the files that could not be opened, for what is said in the end. */
  const run = async (raw: readonly string[], bad: readonly string[] = []): Promise<void> => {
    const texts = raw.filter((entry) => entry.trim() !== '');
    if (busy || texts.length + bad.length === 0) return;
    setBusy({ done: 0, total: 1 });
    const read = await readTexts(texts, kind, variant, (done, total) => setBusy({ done, total }));
    setBusy(null);
    if (typeof read === 'string') {
      onDone([], { text: read, bad: true });
      return;
    }
    const { docs, problems } = read;
    const said = [
      docs.length === 0
        ? strings.gamesNothing
        : kind === 'game'
          ? strings.gamesImported(docs.length)
          : strings.booksImported(docs.length),
      ...(problems.length > 0 ? [strings.gamesProblems(problems.length, problems[0])] : []),
      ...(bad.length > 0 ? [strings.studyFilesBad(bad.length, bad[0])] : []),
    ].join(' ');
    onDone(docs, { text: said, bad: docs.length === 0 || problems.length + bad.length > 0 });
  };
  const readFiles = async (files: readonly File[]): Promise<void> => {
    if (files.reduce((sum, file) => sum + file.size, 0) > MAX_FILE) {
      onDone([], { text: strings.studyFileTooLarge(Math.round(MAX_FILE / 1_000_000)), bad: true });
      return;
    }
    const texts: string[] = [];
    const bad: string[] = [];
    for (const file of files) {
      try {
        const bytes = await file.arrayBuffer();
        texts.push(readBoardFile(new Uint8Array(bytes)) ?? decode(bytes));
      } catch {
        bad.push(file.name);
      }
    }
    await run(texts, bad);
  };
  return (
    <div className="study-import" data-importing={busy ? '' : undefined}>
      <label className="field">
        <span>{strings.gamesImportText}</span>
        <textarea
          name="study-import"
          rows={7}
          spellCheck={false}
          value={text}
          disabled={busy !== null}
          placeholder={
            variant === 'xiangqi' ? '[Event "…"]\n1. P2-5 M8.7 2. M2.3 X9-8 *' : '[Event "…"]\n1. e4 e5 2. Nf3 Nc6 *'
          }
          onChange={(event) => setText(event.target.value)}
        />
      </label>
      <div className="builder-tools">
        <button
          type="button"
          className="primary"
          data-study-import-run=""
          disabled={busy !== null || text.trim() === ''}
          onClick={() => void run([text])}
        >
          {strings.gamesImportDo}
        </button>
        <label className="file-button">
          {strings.gamesImportFile}
          <input
            type="file"
            name="study-file"
            multiple
            accept={variant === 'xiangqi' ? '.pgn,.txt,.json,.xqf,.cbr,.cbl' : '.pgn,.txt,.json'}
            disabled={busy !== null}
            onChange={(event) => {
              void readFiles([...(event.target.files ?? [])]);
              event.target.value = '';
            }}
          />
        </label>
      </div>
      {busy && <p className="meta">{strings.gamesImporting(busy.done, busy.total)}</p>}
    </div>
  );
}

/** The text of a file: UTF-8, or GB 18030 as Chinese collections often are. */
export function decode(bytes: ArrayBuffer): string {
  try {
    return new TextDecoder('utf-8', { fatal: true }).decode(bytes);
  } catch {
    return new TextDecoder('gb18030').decode(bytes);
  }
}
