// A box to play with the keyboard (roadmap 45).
import { useEffect, useState } from 'react';
import type { Move, PlayerView, VariantInfo } from '../../../../shared/protocol/index';
import { strings } from '../../shared/i18n/strings';
import { sameSquares, typedMove } from './typed';

export function TypeMove({
  info,
  view,
  disabled,
  onMove,
  onChoose,
}: {
  info: VariantInfo;
  /** The position the move is for. */
  view: PlayerView;
  disabled: boolean;
  onMove: (move: Move) => void;
  /** The squares are clear, but not what the piece becomes or which piece of a stack goes. */
  onChoose: (moves: Move[]) => void;
}) {
  const [text, setText] = useState('');
  const [fault, setFault] = useState<string | null>(null);
  useEffect(() => setFault(null), [view]);
  const enter = (): void => {
    const typed = text.trim();
    if (typed === '' || disabled) return;
    const found = typedMove(typed, info, view);
    if (found.type === 'none') setFault(strings.typeMoveNone(typed));
    else if (found.type === 'several' && !sameSquares(found.moves)) setFault(strings.typeMoveSeveral(typed));
    else {
      setText('');
      setFault(null);
      if (found.type === 'move') onMove(found.move);
      else onChoose(found.moves);
    }
  };
  return (
    <form
      className="type-move"
      onSubmit={(event) => {
        event.preventDefault();
        enter();
      }}
    >
      <input
        name="typed-move"
        type="text"
        autoComplete="off"
        spellCheck={false}
        maxLength={16}
        value={text}
        placeholder={strings.typeMovePlaceholder}
        aria-label={strings.typeMove}
        title={strings.typeMoveHint}
        aria-invalid={fault !== null}
        onChange={(event) => {
          setText(event.target.value);
          setFault(null);
        }}
      />
      <button type="submit" disabled={disabled || text.trim() === ''}>
        {strings.confirmMove}
      </button>
      {fault && (
        <p className="hint warning" role="status" data-typed-fault="">
          {fault}
        </p>
      )}
    </form>
  );
}
