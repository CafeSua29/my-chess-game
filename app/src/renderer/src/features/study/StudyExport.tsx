import { copyText, saveFile } from '../../shared/lib/files';
import type { Settings } from '../../shared/lib/settings';
import { strings } from '../../shared/i18n/strings';
import { type StudyDoc, studyJson, studyPgn } from '../../shared/lib/study';

/** Takes a book or a game out of the app (roadmap 47): as PGN with its notes and variations, or as JSON
 * with everything that is kept of it. */
export function StudyExport({
  doc,
  blackFirst,
  settings,
  onNotice,
}: {
  doc: StudyDoc;
  blackFirst: boolean;
  settings: Settings;
  onNotice: (text: string) => void;
}) {
  if (doc.nodes.length === 0) return null;
  const pgn = (): string => studyPgn(doc, { traditional: settings.traditional, blackFirst });
  return (
    <div className="study-export">
      <button
        type="button"
        data-study-copy=""
        onClick={() => {
          void copyText(pgn()).then((copied) => onNotice(copied ? strings.bookCopied : strings.pgnCopyFailed));
        }}
      >
        {strings.bookCopy}
      </button>
      <button
        type="button"
        data-study-save="pgn"
        onClick={() => saveFile(`${doc.name || strings.studyGames}.pgn`, pgn(), 'application/x-chess-pgn')}
      >
        {strings.bookSavePgn}
      </button>
      <button
        type="button"
        data-study-save="json"
        onClick={() => saveFile(`${doc.name || strings.studyGames}.json`, studyJson([doc]), 'application/json')}
      >
        {strings.bookSaveJson}
      </button>
    </div>
  );
}
