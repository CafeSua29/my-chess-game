import { type CSSProperties, useMemo, useState } from 'react';
import type {
  ArmyRules,
  ArmySlot,
  Color,
  PieceInfo,
  PlayerView,
  Square,
  VariantInfo,
} from '../../../../shared/protocol/index';
import { Board } from '../../shared/board/Board';
import {
  type Highlight,
  boardGeometry,
  filterPieces,
  moveLines,
  pieceTraits,
  sameSquare,
} from '../../shared/lib/logic';
import { PieceImage } from '../../shared/board/PieceIcon';
import {
  type ArmyFault,
  armyCost,
  armyFaults,
  boardView,
  costOf,
  isRoyal,
  movePiece,
  placeFault,
  placePiece,
  points,
  poolPiece,
  removePiece,
  slotAt,
  swapBanned,
  withPieces,
} from '../../shared/lib/prepare';
import { localName, strings } from '../../shared/i18n/strings';
import { countTraits, liftedBy, traitRows } from '../../shared/lib/synergy';
import { TraitList } from '../../shared/board/SynergyPanel';

/** The board of a game before it starts, as `PreviewGame` gives it. */
export interface EmptyBoard {
  info: VariantInfo;
  tiles: number[];
}

/** Bands of prices the palette can be cut down to, in hundredths of a pawn. */
const COST_BANDS: readonly [number, number][] = [
  [0, 200],
  [200, 400],
  [400, 700],
  [700, Number.POSITIVE_INFINITY],
];

export function pieceName(library: readonly PieceInfo[], id: string): string {
  const piece = library.find((entry) => entry.id === id);
  return piece ? localName(piece) : id;
}

/** What is wrong with an army, or why a piece cannot go somewhere, in words. */
export function faultText(fault: ArmyFault, library: readonly PieceInfo[]): string {
  const names = (ids: readonly string[]): string => ids.map((id) => pieceName(library, id)).join(', ');
  switch (fault.kind) {
    case 'square':
      return strings.faultSquare;
    case 'royal':
      return strings.faultRoyal;
    case 'royal_square':
      return strings.faultRoyalSquare;
    case 'banned':
      return strings.faultBanned(names(fault.pieces));
    case 'unknown':
      return strings.faultUnknown(names(fault.pieces));
    case 'front':
      return strings.faultFront(points(fault.most));
    case 'limit':
      return strings.faultLimit(names([fault.piece]), fault.most);
    case 'budget':
      return strings.faultBudget(points(fault.over));
    case 'full':
      return strings.faultFull(fault.most);
  }
}

/** A board to put pieces on, at the size its column gives it. */
export function EditorBoard({
  info,
  view,
  selected,
  highlights,
  label,
  onSelect,
  onPress,
  onDrop,
  onErase,
}: {
  info: VariantInfo;
  view: PlayerView;
  selected: Square | null;
  highlights: readonly Highlight[];
  label: string;
  onSelect: (square: Square | null) => void;
  onPress: (square: Square) => void;
  onDrop: (from: Square, to: Square) => void;
  /** The right button on a square. */
  onErase: (square: Square) => void;
}) {
  const style = { '--ratio': boardGeometry(info, 'White').aspect } as CSSProperties;
  return (
    <div className="editor-board" style={style} aria-label={label}>
      <Board
        info={info}
        view={view}
        selected={selected}
        targets={[]}
        interactive
        orientation="White"
        highlights={highlights}
        onSelect={onSelect}
        onPress={onPress}
        onDrop={onDrop}
        promotion={null}
        onPromote={() => undefined}
        onCancelPromotion={() => undefined}
        onMark={(from, to) => {
          if (sameSquare(from, to)) onErase(from);
        }}
      />
    </div>
  );
}

export interface PaletteEntry {
  info: PieceInfo;
  /** Under the name: the price, or nothing. */
  note?: string;
  /** Why it cannot be taken now; it is shown greyed. */
  blocked?: string;
  /** The races and classes one of it would lift to their next tier (roadmap 52). */
  lifts?: readonly string[];
}

/** The pieces to choose from, with a search and, where pieces have a price, bands of it. */
export function Palette({
  entries,
  color,
  chosen,
  costs,
  onChoose,
  disabled,
}: {
  entries: readonly PaletteEntry[];
  color: Color;
  chosen: string | null;
  /** The price of a piece, when prices can be chosen by. */
  costs?: (id: string) => number;
  onChoose: (id: string) => void;
  disabled: boolean;
}) {
  const [search, setSearch] = useState('');
  const [band, setBand] = useState(-1);
  const shown = filterPieces(entries, '', search).filter(({ info }) => {
    if (band < 0 || !costs) return true;
    const cost = costs(info.id);
    return cost >= COST_BANDS[band][0] && cost < COST_BANDS[band][1];
  });
  return (
    <div className="palette">
      <input
        className="palette-search"
        type="search"
        value={search}
        placeholder={strings.armySearch}
        aria-label={strings.armySearch}
        onChange={(event) => setSearch(event.target.value)}
      />
      {costs && (
        <div className="palette-bands" role="group" aria-label={strings.armyAnyCost}>
          {[-1, ...COST_BANDS.keys()].map((index) => (
            <button
              key={index}
              type="button"
              className={band === index ? 'active' : ''}
              aria-pressed={band === index}
              onClick={() => setBand(index)}
            >
              {index < 0
                ? strings.armyAnyCost
                : strings.armyCostBand(
                    points(COST_BANDS[index][0]),
                    Number.isFinite(COST_BANDS[index][1]) ? points(COST_BANDS[index][1]) : '',
                  )}
            </button>
          ))}
        </div>
      )}
      <div className="palette-pieces" role="listbox" aria-label={strings.armySearch}>
        {shown.map(({ info, note, blocked, lifts }) => (
          <button
            key={info.id}
            type="button"
            role="option"
            aria-selected={chosen === info.id}
            className={`palette-piece${chosen === info.id ? ' active' : ''}${blocked ? ' blocked' : ''}`}
            data-palette={info.id}
            title={blocked ? `${localName(info)}: ${blocked}` : localName(info)}
            disabled={disabled}
            onClick={() => onChoose(info.id)}
          >
            <span className="palette-art">
              <PieceImage piece={info} kind={info.id} color={color} />
            </span>
            <span className="palette-name">{localName(info)}</span>
            {note && <span className="palette-cost">{note}</span>}
            {lifts && lifts.length > 0 && !blocked && <span className="trait-lifts">▲ {lifts.join(', ')}</span>}
          </button>
        ))}
        {shown.length === 0 && <p className="hint">{strings.libraryEmpty}</p>}
      </div>
    </div>
  );
}

/** How the piece in hand moves, in a few lines. */
export function PieceNote({ piece, library }: { piece: PieceInfo; library: readonly PieceInfo[] }) {
  const lookup = { pieces: [...library], tiles: [] };
  const lines = [...moveLines(piece, lookup), ...pieceTraits(piece, lookup)].slice(0, 5);
  return (
    <div className="palette-note" data-piece-note={piece.id}>
      <strong>{localName(piece)}</strong>
      <ul>
        {lines.map((line) => (
          <li key={line}>{line.charAt(0).toUpperCase() + line.slice(1)}</li>
        ))}
      </ul>
    </div>
  );
}

interface ArmyBuilderProps {
  rules: ArmyRules;
  board: EmptyBoard;
  library: readonly PieceInfo[];
  army: readonly ArmySlot[];
  bans: readonly string[];
  disabled: boolean;
  onChange: (army: ArmySlot[]) => void;
  /** Draws an army; absent where one may only be changed. */
  onRandom?: () => void;
}

/** Builds an army piece by piece within the budget (roadmap 28). */
export function ArmyBuilder({ rules, board, library, army, bans, disabled, onChange, onRandom }: ArmyBuilderProps) {
  const [chosen, setChosen] = useState<string | null>(null);
  const [erasing, setErasing] = useState(false);
  const [selected, setSelected] = useState<Square | null>(null);
  const [refused, setRefused] = useState<string | null>(null);

  const info = useMemo(
    () =>
      withPieces(board.info, library, [
        ...rules.pool.map((piece) => piece.id),
        ...rules.home.map((slot) => slot.piece),
      ]),
    [board.info, library, rules],
  );
  const holding = chosen !== null || erasing;
  const view = useMemo(() => {
    const drawn = boardView(
      info,
      board.tiles,
      army.map((slot) => ({ square: slot.square, color: 'White', piece: slot.piece })),
    );
    // With a piece in hand a press puts it down: the board then lets nothing be dragged.
    return holding ? { ...drawn, perspective: 'Black' as const } : drawn;
  }, [info, board.tiles, army, holding]);
  const palette = useMemo<PaletteEntry[]>(() => {
    const found = new Map(library.map((piece) => [piece.id, piece]));
    return [...rules.pool]
      .sort((a, b) => a.cost - b.cost || a.id.localeCompare(b.id))
      .flatMap((piece) => {
        const entry = found.get(piece.id);
        if (!entry) return [];
        const limit = piece.limit !== undefined ? ` · ${strings.armyLimit(piece.limit)}` : '';
        return [
          {
            info: entry,
            note: strings.armyCost(points(piece.cost)) + limit,
            blocked: bans.includes(piece.id) ? strings.armyBanned : undefined,
          },
        ];
      });
  }, [library, rules, bans]);

  /** The races and classes of the army, where the mode counts them (roadmap 52). */
  const traits = useMemo(() => rules.traits ?? [], [rules.traits]);
  const counts = useMemo(() => {
    const kinds = army.flatMap((slot) => library.find((piece) => piece.id === slot.piece) ?? []);
    return countTraits(traits, kinds);
  }, [traits, army, library]);

  const cost = armyCost(rules, army);
  const faults = armyFaults(rules, army, bans);
  const banned = army.some((slot) => bans.includes(slot.piece));
  const highlights: Highlight[] = rules.squares.flatMap((square): Highlight[] => {
    const slot = slotAt(army, square);
    if (slot && bans.includes(slot.piece)) return [{ square, mark: 'red' }];
    if (chosen) return placeFault(rules, army, bans, square, chosen) === null ? [{ square, mark: 'green' }] : [];
    return slot ? [] : [{ square, mark: 'blue' }];
  });

  const erase = (square: Square): void => {
    const slot = slotAt(army, square);
    if (!slot || disabled) return;
    if (isRoyal(rules, slot.piece)) setRefused(strings.faultRoyal);
    else {
      setRefused(null);
      onChange(removePiece(army, square));
    }
  };
  const press = (square: Square): void => {
    if (disabled) return;
    if (erasing) {
      erase(square);
      return;
    }
    if (chosen) {
      const fault = placeFault(rules, army, bans, square, chosen);
      if (fault) {
        setRefused(faultText(fault, library));
        return;
      }
      setRefused(null);
      onChange(placePiece(army, square, chosen));
      return;
    }
    if (selected) {
      move(selected, square);
      return;
    }
    setSelected(null);
  };
  const move = (from: Square, to: Square): void => {
    if (disabled) return;
    const next = movePiece(rules, army, from, to);
    setSelected(null);
    if (next) {
      setRefused(null);
      onChange(next);
      return;
    }
    const slot = slotAt(army, from);
    if (!rules.squares.some((square) => sameSquare(square, to))) setRefused(strings.faultSquare);
    else if (slot && isRoyal(rules, slot.piece)) setRefused(strings.faultRoyalSquare);
    else setRefused(strings.faultFront(points(rules.front_cost)));
  };
  const take = (id: string | null, eraser = false): void => {
    setChosen(id);
    setErasing(eraser);
    setSelected(null);
    setRefused(null);
  };

  const shownId = chosen ?? (selected ? slotAt(army, selected)?.piece : undefined);
  const shown = library.find((piece) => piece.id === shownId);
  const share = Math.min(100, rules.budget > 0 ? (cost / rules.budget) * 100 : 0);
  return (
    <div className="builder" data-army-cost={cost} data-army-budget={rules.budget}>
      <div className="builder-side">
        <div className="budget" data-over={cost > rules.budget || undefined}>
          <span className="budget-text">
            <strong>{strings.armyPoints(points(cost), points(rules.budget))}</strong>
            <span>
              {cost > rules.budget
                ? strings.armyOver(points(cost - rules.budget))
                : strings.armyPointsLeft(points(rules.budget - cost))}
            </span>
            <span>{strings.armyPieces(army.length, rules.max_pieces)}</span>
          </span>
          <span className="budget-bar" aria-hidden="true">
            <span style={{ width: `${share}%` }} />
          </span>
        </div>
        <EditorBoard
          info={info}
          view={view}
          selected={selected}
          highlights={highlights}
          label={strings.armyBoardLabel}
          onSelect={setSelected}
          onPress={press}
          onDrop={move}
          onErase={erase}
        />
        <div className="builder-tools">
          <button
            type="button"
            className={erasing ? 'active' : ''}
            aria-pressed={erasing}
            data-army-tool="erase"
            disabled={disabled}
            onClick={() => take(null, !erasing)}
          >
            {strings.armyErase}
          </button>
          {onRandom && (
            <button type="button" data-army-tool="random" disabled={disabled} onClick={onRandom}>
              {strings.armyRandom}
            </button>
          )}
          <button type="button" data-army-tool="ordinary" disabled={disabled} onClick={() => onChange([...rules.home])}>
            {strings.armyOrdinary}
          </button>
          <button
            type="button"
            data-army-tool="clear"
            disabled={disabled}
            onClick={() => onChange(army.filter((slot) => isRoyal(rules, slot.piece)))}
          >
            {strings.armyClear}
          </button>
          {banned && (
            <button
              type="button"
              className="primary"
              data-army-tool="swap"
              disabled={disabled}
              onClick={() => onChange(swapBanned(rules, army, bans))}
            >
              {strings.armySwapBanned}
            </button>
          )}
        </div>
        {refused && <p className="hint warning army-refused">{refused}</p>}
        {faults.length > 0 && (
          <ul className="army-faults">
            {faults.map((fault) => (
              <li key={fault.kind + (fault.kind === 'limit' ? fault.piece : '')} data-fault={fault.kind}>
                {faultText(fault, library)}
              </li>
            ))}
          </ul>
        )}
      </div>
      <div className="builder-side">
        <p className="hint">{strings.armyPaletteHint}</p>
        {shown && <PieceNote piece={shown} library={library} />}
        {traits.length > 0 && (
          <details className="builder-traits" open>
            <summary>{strings.synergyTitle}</summary>
            <p className="hint">{strings.synergyHint}</p>
            <TraitList rows={traitRows(traits, counts)} pieceName={(id) => pieceName(library, id)} />
          </details>
        )}
        <Palette
          entries={palette.map((entry) => ({ ...entry, lifts: liftedBy(traits, counts, entry.info).map(localName) }))}
          color="White"
          chosen={chosen}
          costs={(id) => (poolPiece(rules, id) ? costOf(rules, id) : 0)}
          disabled={disabled}
          onChoose={(id) => take(chosen === id ? null : id)}
        />
      </div>
    </div>
  );
}
