// Any position as the start of a book (roadmap 49): set up by hand or given as a FEN. The host says
// whether it can be played.
import { useState } from 'react';
import type { PositionDef } from '../../../../shared/protocol/index';
import { PositionEditor } from '../setup/PositionEditor';
import { positionOf as placed } from '../../shared/lib/prepare';
import { useGround } from '../setup/PrepareStep';
import { strings } from '../../shared/i18n/strings';
import { type StudyVariant, fenOfPosition } from '../../shared/lib/study';
import { StudyHead, positionOf } from './StudyBoard';
import { TEMPO_BOARD } from '../setup/tempo';

export function StudyPosition({
  variant,
  onDone,
  onBack,
}: {
  variant: StudyVariant;
  onDone: (fen: string) => void;
  onBack: () => void;
}) {
  const ground = useGround('classic', TEMPO_BOARD[variant], 0, true);
  const [chosen, setChosen] = useState<PositionDef | null>(null);
  const [text, setText] = useState('');
  const [problem, setProblem] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  /** Asks the host about `fen`; what it says comes back as text, or as the position. */
  const read = async (fen: string) => {
    setBusy(true);
    const found = await positionOf({ variant, fen });
    setBusy(false);
    setProblem(typeof found === 'string' ? found : null);
    return typeof found === 'string' ? null : found;
  };
  const show = async (): Promise<void> => {
    const found = await read(text.trim());
    if (found) setChosen(placed(found.study.view.cells, found.info.width, found.study.view.to_move));
  };

  if (ground === null || typeof ground === 'string') {
    return (
      <div className="club-page study">
        <StudyHead title={strings.positionBook} onBack={onBack} />
        <p className={ground ? 'error' : 'hint'}>{ground ?? strings.prepareLoading}</p>
      </div>
    );
  }
  const { info } = ground.board;
  const position = chosen ?? ground.usual;
  const start = async (): Promise<void> => {
    const found = await read(fenOfPosition(position, info));
    if (found) onDone(found.study.fen);
  };
  return (
    <div className="club-page study study-position" data-study-position={variant}>
      <StudyHead title={strings.positionBook} onBack={onBack} />
      <p className="hint">{strings.positionBookHint}</p>
      <div className="fen-row">
        <label className="field">
          <span>FEN</span>
          <input
            name="study-fen"
            type="text"
            autoComplete="off"
            spellCheck={false}
            maxLength={300}
            value={text}
            disabled={busy}
            onChange={(event) => setText(event.target.value)}
          />
        </label>
        <button type="button" data-study-fen="" disabled={busy || text.trim() === ''} onClick={() => void show()}>
          {strings.positionFromFen}
        </button>
        <button
          type="button"
          className="primary"
          data-study-position-start=""
          disabled={busy}
          onClick={() => void start()}
        >
          {strings.positionBookStart}
        </button>
      </div>
      {problem && (
        <p className="error" role="alert">
          {problem}
        </p>
      )}
      <PositionEditor
        board={ground.board}
        library={info.pieces}
        placeable={info.pieces.map((piece) => piece.id)}
        position={position}
        usual={ground.usual}
        disabled={busy}
        onChange={(next) => {
          setProblem(null);
          setChosen(next);
        }}
      />
    </div>
  );
}
