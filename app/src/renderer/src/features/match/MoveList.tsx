import { useEffect, useRef } from 'react';
import type { CSSProperties } from 'react';
import type { MoveRecord, Outcome, VariantInfo } from '../../../../shared/protocol/index';
import {
  colorName,
  figurine,
  itemMoveText,
  moveRounds,
  moveRows,
  recordText,
  resultScore,
  type TurnKind,
  verdictMark,
} from '../../shared/lib/logic';
import { colorClass } from '../../shared/board/pieces';
import { PieceIcon } from '../../shared/board/PieceIcon';
import { strings } from '../../shared/i18n/strings';

interface MoveListProps {
  info: VariantInfo;
  moves: readonly MoveRecord[];
  outcome?: Outcome;
  /** The index of the move whose position is on the board; the last move by default, -1 for the
   * starting position. */
  current?: number;
  /** Shows the position after a turn (1 for the first); without it the moves are not buttons. */
  onPick?: (turn: number) => void;
  /** What the analysis thought of each move, by its index in `moves` (roadmap 17). */
  verdicts?: ReadonlyMap<number, TurnKind>;
  /** Moves of xiangqi as they are written in Vietnam. */
  traditional?: boolean;
}

interface NotationProps {
  info: VariantInfo;
  record: MoveRecord;
  index: number;
  current: boolean;
  onPick?: (turn: number) => void;
  verdict?: TurnKind;
  traditional: boolean;
}

function Notation({ info, record, index, current, onPick, verdict, traditional }: NotationProps) {
  const hidden = record.notation === undefined;
  const judged = verdict !== undefined && verdict !== 'good' ? ` verdict-${verdict}` : '';
  const className = `move${hidden ? ' hidden' : ''}${current ? ' current' : ''}${judged}`;
  const title = hidden
    ? strings.moveHidden
    : verdict !== undefined && verdict !== 'good'
      ? strings.verdictName(verdict)
      : undefined;
  let content;
  if (hidden) {
    content = '?';
  } else {
    const { kind, text } = figurine(recordText(record, traditional), record.piece);
    content = (
      <>
        {kind && <PieceIcon info={info} kind={kind} color={record.color} />}
        {/* In duck chess "&e5" is where the duck went (roadmap 45). */}
        {info.duck ? text.replace(/ → &/g, ' 🦆') : itemMoveText(info, text)}
        {verdict && verdictMark(verdict) && <span className="verdict-mark">{verdictMark(verdict)}</span>}
      </>
    );
  }
  if (!onPick) {
    return (
      <span className={className} title={title}>
        {content}
      </span>
    );
  }
  return (
    <button
      type="button"
      className={className}
      title={title}
      data-turn={index + 1}
      data-verdict={verdict}
      onClick={() => onPick(index + 1)}
    >
      {content}
    </button>
  );
}

/** The moves two by two, like a score sheet; moves the player may not know are a "?". */
export function MoveList({ info, moves, outcome, current, onPick, verdicts, traditional = false }: MoveListProps) {
  const list = useRef<HTMLDivElement>(null);
  const end = useRef<HTMLDivElement>(null);
  useEffect(() => {
    end.current?.scrollIntoView({ block: 'nearest' });
  }, [moves.length]);
  const lastIndex = current ?? moves.length - 1;
  useEffect(() => {
    list.current?.querySelector('.move.current')?.scrollIntoView({ block: 'nearest' });
  }, [lastIndex]);
  const rows = moveRows(moves);
  if (info.players > 2) {
    // One row per round, each move after the colour of its player.
    const rounds = moveRounds(moves);
    return (
      <div ref={list} className="move-list" aria-label={strings.tabMoves}>
        {rounds.length === 0 && <p className="hint">{strings.movesEmpty}</p>}
        {rounds.map((round) => (
          <div key={round.number} className="move-row round" style={{ '--seats': info.players } as CSSProperties}>
            <span className="move-number">{round.number}.</span>
            {round.entries.map(({ record, index }) => (
              <span key={index} className="move-entry" title={colorName(record.color)}>
                <span className={`color-chip ${colorClass(record.color)}`} aria-hidden="true" />
                <Notation
                  info={info}
                  record={record}
                  index={index}
                  current={index === lastIndex}
                  onPick={onPick}
                  verdict={verdicts?.get(index)}
                  traditional={traditional}
                />
              </span>
            ))}
          </div>
        ))}
        {outcome && <div className="move-result">{resultScore(outcome, info)}</div>}
        <div ref={end} />
      </div>
    );
  }
  return (
    <div ref={list} className="move-list" aria-label={strings.tabMoves}>
      {rows.length === 0 && <p className="hint">{strings.movesEmpty}</p>}
      {rows.map((row) => (
        <div key={row.number} className="move-row">
          <span className="move-number">{row.number}.</span>
          {row.white ? (
            <Notation
              info={info}
              record={row.white}
              index={row.whiteIndex ?? 0}
              current={row.whiteIndex === lastIndex}
              onPick={onPick}
              verdict={verdicts?.get(row.whiteIndex ?? 0)}
              traditional={traditional}
            />
          ) : (
            <span className="move empty">…</span>
          )}
          {row.black ? (
            <Notation
              info={info}
              record={row.black}
              index={row.blackIndex ?? 0}
              current={row.blackIndex === lastIndex}
              onPick={onPick}
              verdict={verdicts?.get(row.blackIndex ?? 0)}
              traditional={traditional}
            />
          ) : (
            <span />
          )}
        </div>
      ))}
      {outcome && <div className="move-result">{resultScore(outcome)}</div>}
      <div ref={end} />
    </div>
  );
}
