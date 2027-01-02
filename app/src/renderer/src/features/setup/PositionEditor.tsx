import { useMemo, useState } from 'react';
import type { Color, PieceInfo, PositionDef, Square } from '../../../../shared/protocol/index';
import { type EmptyBoard, EditorBoard, Palette, type PaletteEntry, PieceNote } from './ArmyBuilder';
import { cellAt, namingOf, playerColors, sideName } from '../../shared/lib/logic';
import { colorClass } from '../../shared/board/pieces';
import { boardView, movePlaced, setPlaced, withPieces } from '../../shared/lib/prepare';
import { strings } from '../../shared/i18n/strings';

interface PositionEditorProps {
  board: EmptyBoard;
  library: readonly PieceInfo[];
  /** Ids of the pieces that may stand on the board. */
  placeable: readonly string[];
  position: PositionDef;
  /** The position the game usually starts from. */
  usual: PositionDef;
  disabled: boolean;
  onChange: (position: PositionDef) => void;
}

type Tool = 'move' | 'erase' | 'place';

/** Sets up a position by hand (roadmap 28): which pieces, where, and who moves first. */
export function PositionEditor({
  board,
  library,
  placeable,
  position,
  usual,
  disabled,
  onChange,
}: PositionEditorProps) {
  const [tool, setTool] = useState<Tool>('move');
  const [color, setColor] = useState<Color>('White');
  const [chosen, setChosen] = useState<string | null>(null);
  const [selected, setSelected] = useState<Square | null>(null);
  const colors = playerColors(board.info.players);

  const info = useMemo(
    () => withPieces(board.info, library, [...placeable, ...position.pieces.map((placed) => placed.piece)]),
    [board.info, library, placeable, position.pieces],
  );
  // The pieces of the colour chosen are the ones that can be dragged; with a piece or the eraser in
  // hand a press acts on the square instead.
  const view = useMemo(
    () => ({
      ...boardView(info, board.tiles, position.pieces),
      perspective: tool === 'move' ? color : ('Yellow' as const),
    }),
    [info, board.tiles, position.pieces, tool, color],
  );
  const palette = useMemo<PaletteEntry[]>(() => {
    const own = new Set(board.info.pieces.map((piece) => piece.id));
    const allowed = library.filter((piece) => placeable.includes(piece.id));
    // The pieces of the game itself come first, its royal piece before all.
    const order = (piece: PieceInfo): number => (own.has(piece.id) ? (piece.royal ? 0 : 1) : 2);
    return allowed
      .sort((a, b) => order(a) - order(b) || a.value - b.value || a.id.localeCompare(b.id))
      .map((piece) => ({ info: piece }));
  }, [board.info.pieces, library, placeable]);

  const erase = (square: Square): void => {
    if (!disabled) onChange(setPlaced(position, square, null));
  };
  const press = (square: Square): void => {
    if (disabled) return;
    if (tool === 'erase') {
      erase(square);
      return;
    }
    if (tool === 'place' && chosen) {
      const cell = cellAt(view, square);
      const same = cell.type === 'Piece' && cell.kind === chosen && cell.color === color;
      onChange(setPlaced(position, square, same ? null : { color, piece: chosen }));
      return;
    }
    if (selected) {
      onChange(movePlaced(position, selected, square));
      setSelected(null);
      return;
    }
    setSelected(cellAt(view, square).type === 'Piece' ? square : null);
  };
  const pick = (next: Tool, piece: string | null = null): void => {
    setTool(next);
    setChosen(piece);
    setSelected(null);
  };

  const cell = selected ? cellAt(view, selected) : null;
  const shownId = chosen ?? (cell?.type === 'Piece' ? cell.kind : undefined);
  const shown = library.find((piece) => piece.id === shownId);
  return (
    <div
      className="builder position-editor"
      data-position-pieces={position.pieces.length}
      data-naming={namingOf(board.info)}
    >
      <div className="builder-side">
        <div className="field">
          <span>{strings.positionToMove}</span>
          <div className="segmented many" role="radiogroup" aria-label={strings.positionToMove}>
            {colors.map((entry) => (
              <button
                key={entry}
                type="button"
                role="radio"
                aria-checked={position.to_move === entry}
                className={position.to_move === entry ? 'active' : ''}
                data-position-first={entry}
                disabled={disabled}
                onClick={() => onChange({ ...position, to_move: entry })}
              >
                <span className={`color-chip ${colorClass(entry)}`} aria-hidden="true" />
                {sideName(board.info, entry)}
              </button>
            ))}
          </div>
        </div>
        <EditorBoard
          info={info}
          view={view}
          selected={selected}
          highlights={[]}
          label={strings.preparePosition}
          onSelect={setSelected}
          onPress={press}
          onDrop={(from, to) => {
            setSelected(null);
            if (!disabled) onChange(movePlaced(position, from, to));
          }}
          onErase={erase}
        />
        <div className="builder-tools">
          <button
            type="button"
            className={tool === 'move' ? 'active' : ''}
            aria-pressed={tool === 'move'}
            data-position-tool="move"
            disabled={disabled}
            onClick={() => pick('move')}
          >
            {strings.positionMove}
          </button>
          <button
            type="button"
            className={tool === 'erase' ? 'active' : ''}
            aria-pressed={tool === 'erase'}
            data-position-tool="erase"
            disabled={disabled}
            onClick={() => pick('erase')}
          >
            {strings.positionErase}
          </button>
          <button type="button" data-position-tool="usual" disabled={disabled} onClick={() => onChange({ ...usual })}>
            {strings.positionUsual}
          </button>
          <button
            type="button"
            data-position-tool="clear"
            disabled={disabled}
            onClick={() => onChange({ ...position, pieces: [] })}
          >
            {strings.positionClear}
          </button>
        </div>
        <p className="hint">{strings.positionPieces(position.pieces.length)}</p>
      </div>
      <div className="builder-side">
        <p className="hint">{strings.positionHint}</p>
        <div className="segmented many" role="radiogroup" aria-label={strings.colorLabel}>
          {colors.map((entry) => (
            <button
              key={entry}
              type="button"
              role="radio"
              aria-checked={color === entry}
              className={color === entry ? 'active' : ''}
              data-position-color={entry}
              disabled={disabled}
              onClick={() => setColor(entry)}
            >
              <span className={`color-chip ${colorClass(entry)}`} aria-hidden="true" />
              {sideName(board.info, entry)}
            </button>
          ))}
        </div>
        {shown && <PieceNote piece={shown} library={library} />}
        <Palette
          entries={palette}
          color={color}
          chosen={tool === 'place' ? chosen : null}
          disabled={disabled}
          onChoose={(id) => (tool === 'place' && chosen === id ? pick('move') : pick('place', id))}
        />
      </div>
    </div>
  );
}
