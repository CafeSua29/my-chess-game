// A board that is not the game going on (roadmap 28): the puzzles and the lessons use it. It picks pieces up, asks
// for a promotion and drops pieces from the hand; what a move does is decided by its owner.
import { type CSSProperties, useEffect, useState } from 'react';
import type { Color, Move, PlayerView, Square, VariantInfo } from '../../../../shared/protocol/index';
import { Board, type PromotionChoice } from './Board';
import { Hand } from './Hand';
import {
  type Flight,
  bestPromotion,
  cellAt,
  dropsOf,
  duckMove,
  duckMoves,
  handOf,
  movesBetween,
  movesFrom,
  sameSquare,
  tableSeats,
} from '../lib/logic';

interface TrialBoardProps {
  info: VariantInfo;
  view: PlayerView;
  /** The side at the bottom, whoever moves. */
  orientation: Color;
  /** The player may move now. */
  interactive: boolean;
  onMove: (mv: Move) => void;
  hint?: Move | null;
  /** A square to point at: the piece a hint is about. */
  marked?: Square | null;
  /** The squares a lesson is about. */
  marks?: readonly Square[];
  autoPromote?: boolean;
  flights?: readonly Flight[];
  coordinates: boolean;
  showLegal: boolean;
}

const NO_MARKS: readonly Square[] = [];

export function TrialBoard({
  info,
  view,
  orientation,
  interactive,
  onMove,
  hint = null,
  marked = null,
  marks = NO_MARKS,
  autoPromote = false,
  flights,
  coordinates,
  showLegal,
}: TrialBoardProps) {
  const [selected, setSelected] = useState<Square | null>(null);
  const [held, setHeld] = useState<string | null>(null);
  const [promotion, setPromotion] = useState<PromotionChoice | null>(null);
  useEffect(() => {
    setSelected(null);
    setHeld(null);
    setPromotion(null);
  }, [view]);

  const clear = (): void => {
    setSelected(null);
    setHeld(null);
    setPromotion(null);
  };
  const play = (from: Square, to: Square): boolean => {
    const choices = movesBetween(view.legal_moves, from, to);
    if (choices.length === 0) return false;
    const best = choices.length === 1 ? choices[0] : autoPromote ? bestPromotion(choices, info) : undefined;
    if (best) {
      clear();
      onMove(best);
    } else setPromotion({ from, to, options: choices });
    return true;
  };
  const press = (square: Square): void => {
    if (!interactive) return;
    if (view.continuation?.duck) {
      const placed = duckMove(view, square);
      if (placed) onMove(placed);
      return;
    }
    if (held) {
      const drop = dropsOf(view.legal_moves, held).find((move) => sameSquare(move.to, square));
      clear();
      if (drop) onMove(drop);
      return;
    }
    if (selected && play(selected, square)) return;
    const cell = cellAt(view, square);
    const own = cell.type === 'Piece' && cell.color === view.perspective;
    setPromotion(null);
    setSelected(own && !(selected && sameSquare(selected, square)) ? square : null);
  };
  const hand = (color: Color) => {
    const pieces = handOf(info, view, color);
    if (!pieces) return null;
    const mine = interactive && color === view.perspective;
    const toggle = (kind: string): void => {
      setSelected(null);
      setPromotion(null);
      setHeld((current) => (current === kind ? null : kind));
    };
    return (
      <Hand
        info={info}
        color={color}
        pieces={pieces}
        droppable={
          mine ? pieces.map((entry) => entry.kind).filter((kind) => dropsOf(view.legal_moves, kind).length > 0) : []
        }
        held={mine ? held : null}
        onHold={(kind, event) => {
          event.preventDefault();
          toggle(kind);
        }}
        onToggle={toggle}
      />
    );
  };
  const other: Color = orientation === 'White' ? 'Black' : 'White';
  // At two tables: the hands of both players on either side.
  const seats = tableSeats(info, orientation);
  const hands = (colors: Color[]) => (
    <div className={`trial-hand${seats ? ' tables' : ''}`}>
      {colors.map((color) => (
        <div key={color}>{hand(color)}</div>
      ))}
    </div>
  );
  const targets = !interactive
    ? []
    : view.continuation?.duck
      ? duckMoves(view.legal_moves)
      : held
        ? dropsOf(view.legal_moves, held)
        : selected
          ? movesFrom(view.legal_moves, selected)
          : [];
  return (
    <div className="trial-board" style={{ '--ratio': info.width / info.height } as CSSProperties}>
      {info.drops && hands(seats?.top ?? [other])}
      <div
        className={`board-frame${coordinates ? '' : ' no-coords'}${showLegal ? '' : ' no-legal'}${interactive && view.continuation?.duck ? ' placing-duck' : ''}`}
      >
        <Board
          info={info}
          view={view}
          selected={selected}
          targets={targets}
          interactive={interactive}
          onSelect={(square) => {
            if (!interactive || view.continuation?.duck) return;
            setHeld(null);
            setPromotion(null);
            setSelected(square);
          }}
          onPress={press}
          onDrop={(from, to) => {
            if (interactive) play(from, to);
          }}
          promotion={promotion}
          onPromote={(move) => {
            clear();
            onMove(move);
          }}
          onCancelPromotion={() => setPromotion(null)}
          orientation={orientation}
          hint={hint}
          highlights={[
            ...marks.map((square) => ({ square, mark: 'yellow' as const })),
            ...(marked ? [{ square: marked, mark: 'green' as const }] : []),
          ]}
          flights={flights}
        />
      </div>
      {info.drops && hands(seats?.bottom ?? [orientation])}
    </div>
  );
}
