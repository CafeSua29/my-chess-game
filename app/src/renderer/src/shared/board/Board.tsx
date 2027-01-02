import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import type { CSSProperties, PointerEvent as ReactPointerEvent } from 'react';
import type { Color, HintLine, Move, PlayerView, Square, VariantInfo } from '../../../../shared/protocol/index';
import type { ItemFlash } from '../lib/itemUse';
import {
  type Arrow,
  FIRE,
  FLIP,
  type Flight,
  type Highlight,
  type Mark,
  type Premove,
  arrowPoints,
  boardGeometry,
  boardPlacement,
  carriedAt,
  cellAt,
  cellShade,
  checkedSquare,
  driftArrow,
  edgeLabels,
  halfTurn,
  isHole,
  goalAt,
  groundNotes,
  isOwnPiece,
  kindNames,
  liesDown,
  markFor,
  moveName,
  myLastSquares,
  portalIndexAt,
  reallyIs,
  portalLandings,
  nativeBoard,
  palaceDiagonals,
  portalsNow,
  promotedFrom,
  promotionPlacement,
  riverAbove,
  sameSquare,
  sideName,
  sideways,
  squareName,
  tileAt,
  unitOptionText,
  unitOptions,
  upcomingChanges,
  zonesAt,
} from '../lib/logic';
import { AidLayers, type BoardAids, GhostPiece, aidsBySquare } from './Aids';
import { FLIGHT_MS, boardOptions } from './boardOptions';
import { PointLines, ShapeLines } from './BoardLines';
import { GroundSwatch, PORTAL_COLOURS } from './Ground';
import { PieceIcon } from './PieceIcon';
import { localName, strings } from '../i18n/strings';

export interface PromotionChoice {
  from: Square;
  to: Square;
  options: Move[];
  /** Roadmap 23: not a promotion but which piece of the square goes, and how. */
  units?: boolean;
  /** Offers to pick up the piece on `to` instead (it is one of the player's own). */
  reselect?: boolean;
}

interface BoardProps {
  info: VariantInfo;
  view: PlayerView;
  /** The square the player picked up a piece from. */
  selected: Square | null;
  /** Legal moves of the selected piece, or of a piece picked up from the hand; their targets are
   * marked. */
  targets: readonly Move[];
  /** The player may move now: pieces can be picked up and dragged. */
  interactive: boolean;
  /** Picks a piece up (or puts it down with null). */
  onSelect: (square: Square | null) => void;
  /** A click (or Enter) on a square: select, move or deselect, as the game decides. */
  onPress: (square: Square) => void;
  /** A piece dragged from `from` and let go over `to`. */
  onDrop: (from: Square, to: Square) => void;
  promotion: PromotionChoice | null;
  onPromote: (move: Move) => void;
  onCancelPromotion: () => void;
  /** The player meant to pick up the piece on the target, not to move onto it. */
  onReselect?: (square: Square) => void;
  /** The player sitting at the bottom of the screen: the view's player, or the other one when the
   * board is flipped. */
  orientation?: Color;
  /** Arrows and coloured squares drawn with the right mouse button. */
  arrows?: readonly Arrow[];
  highlights?: readonly Highlight[];
  /** A move suggested by the hint button, drawn as an arrow of its own colour. */
  hint?: Move | null;
  /** Other moves the hint names (roadmap 39), as paler arrows. */
  hintOthers?: readonly HintLine[];
  /** Moves set up during the opponent's turn, in the order they will be played. `view` already
   * shows the pieces where these moves put them. */
  premoves?: readonly Premove[];
  /** Pieces to slide to where they now stand; a new array starts the animation again. */
  flights?: readonly Flight[];
  /** An item was just used on a square (roadmap 57): it flashes once. */
  flash?: ItemFlash | null;
  /** Ghosts of pieces gone into the fog, squares under attack, what a move would show (roadmap 64). */
  aids?: BoardAids | null;
  /** Draws (or rubs out) an arrow, or colours a square when `from` and `to` are the same square. */
  onMark?: (from: Square, to: Square, mark: Mark) => void;
  /** A press of the left button: the drawn marks go away. */
  onClearMarks?: () => void;
  /** Says what a tile or a portal does, over the board, when the pointer rests on its square or a
   * finger is held on it (roadmap 34). */
  tips?: boolean;
  /** The pointer came over a square (or left the board, with null): the piece there is shown
   * beside the board. */
  onHover?: (square: Square | null) => void;
  /** A finger or a pen held still on a square (no hovering on a touch screen): the piece there
   * is opened in full, as the I key does. */
  onLongPress?: (square: Square) => void;
}

/** A press that moves less than this is a click, not a drag. */
export const DRAG_THRESHOLD = 5;
/** How long a finger stays on a square before it counts as a long press, in milliseconds. */
export const LONG_PRESS_MS = 550;
/** How long the pointer rests on a square before the board says what lies there, in milliseconds. */
const TIP_MS = 450;

interface Drag {
  from: Square;
  pointerId: number;
  startX: number;
  startY: number;
  /** The piece was already picked up before this press: a click puts it down. */
  wasSelected: boolean;
  moving: boolean;
}

function touches(move: Move | undefined, square: Square): boolean {
  return move !== undefined && (sameSquare(move.from, square) || sameSquare(move.to, square));
}

/** The board square under a point of the screen, read from the `data-square` of the element there. */
export function squareAt(x: number, y: number, view: PlayerView): Square | null {
  for (const element of document.elementsFromPoint(x, y)) {
    const name = (element as HTMLElement).dataset?.square;
    if (!name) continue;
    const file = name.charCodeAt(0) - 97;
    const rank = Number(name.slice(1)) - 1;
    if (file >= 0 && file < view.width && rank >= 0 && rank < view.height) return { file, rank };
  }
  return null;
}

/** How many squares wide the chooser of roadmap 23 is: room for a sentence. */
const CHOOSER_SQUARES = 5;

/** Where that chooser opens: next to its target, below it in the upper half of the board and above
 * it in the lower half, never over the edge. */
function unitPlacement(rows: Square[][], target: Square): CSSProperties {
  const row = Math.max(
    0,
    rows.findIndex((squares) => squares.some((square) => sameSquare(square, target))),
  );
  const files = rows[row]?.length ?? 8;
  const column = rows[row]?.findIndex((square) => sameSquare(square, target)) ?? 0;
  const width = Math.min(CHOOSER_SQUARES, files);
  const left = Math.max(0, Math.min(files - width, column - (width - 1) / 2));
  const place: CSSProperties = { left: `${(left / files) * 100}%`, width: `${(width / files) * 100}%` };
  if (row < rows.length / 2) {
    const edge = ((row + 1) / rows.length) * 100;
    return { ...place, top: `${edge}%`, maxHeight: `${100 - edge}%` };
  }
  const edge = ((rows.length - row) / rows.length) * 100;
  return { ...place, bottom: `${edge}%`, maxHeight: `${100 - edge}%` };
}

export function Board({
  info,
  view,
  selected,
  targets,
  interactive,
  onSelect,
  onPress,
  onDrop,
  promotion,
  onPromote,
  onCancelPromotion,
  onReselect,
  orientation,
  arrows = [],
  highlights = [],
  hint = null,
  hintOthers = [],
  premoves = [],
  flights = [],
  flash = null,
  aids = null,
  onMark,
  onClearMarks,
  onHover,
  onLongPress,
  tips = false,
}: BoardProps) {
  const boardRef = useRef<HTMLDivElement>(null);
  // The square whose tile or portal is being explained, and the timer that opens the note.
  const [tip, setTip] = useState<Square | null>(null);
  const tipTimer = useRef<number | undefined>(undefined);
  const closeTip = (): void => {
    window.clearTimeout(tipTimer.current);
    setTip(null);
  };
  useEffect(() => () => window.clearTimeout(tipTimer.current), []);
  const drag = useRef<Drag | null>(null);
  // A finger held on a square: the timer that opens the piece, and where the finger came down.
  const press = useRef<{ timer: number; pointerId: number; x: number; y: number } | null>(null);
  const endPress = (): void => {
    if (press.current) window.clearTimeout(press.current.timer);
    press.current = null;
  };
  useEffect(() => endPress, []);
  // Position of the dragged piece inside the board, in pixels; null while nothing is dragged.
  const [ghost, setGhost] = useState<{ x: number; y: number; from: Square } | null>(null);
  // An arrow being drawn with the right button: where it started and the square under the pointer.
  const drawing = useRef<{ from: Square; pointerId: number } | null>(null);
  const [drawTo, setDrawTo] = useState<{ from: Square; to: Square; mark: Mark } | null>(null);

  const bottom = orientation ?? view.perspective;
  // Hexagons, the three halves of the three-kingdoms board (roadmap 19) and the cells of a round one
  // (roadmap 41) are placed by hand; a board of squares is a grid.
  const placed = boardPlacement(info, bottom);
  const { cells: spots, rows } = placed;
  const kingdoms = placed.shape === 'kingdoms';
  const round = placed.shape === 'round';
  const native = nativeBoard(info);
  const labels = spots ? null : edgeLabels(rows, (square) => isHole(info, view, square), info.counted_files);
  const geometry = boardGeometry(info, bottom);
  const hasNote = (square: Square): boolean => tips && groundNotes(info, view, square, bottom).length > 0;
  /** The pointer came over `square`: what lies there is told if it stays. */
  const restOn = (square: Square): void => {
    closeTip();
    if (hasNote(square)) tipTimer.current = window.setTimeout(() => setTip(square), TIP_MS);
  };

  // Slide the pieces that just moved from where they were; the move itself is already on the board.
  // Each array slides once: the same one given again (after a review, a flip) does not.
  const slid = useRef<readonly Flight[] | null>(null);
  useLayoutEffect(() => {
    const board = boardRef.current;
    if (!board || flights.length === 0 || slid.current === flights) return undefined;
    slid.current = flights;
    const animations: Animation[] = [];
    for (const flight of flights) {
      const from = board.querySelector(`[data-square="${squareName(flight.from)}"]`);
      const to = board.querySelector(`[data-square="${squareName(flight.to)}"]`);
      const piece = to?.querySelector<HTMLElement>('.piece');
      if (!from || !to || !piece || typeof piece.animate !== 'function') continue;
      const cargo = to.querySelector<HTMLElement>('.cargo');
      const a = from.getBoundingClientRect();
      const b = to.getBoundingClientRect();
      const dx = a.left + a.width / 2 - (b.left + b.width / 2);
      const dy = a.top + a.height / 2 - (b.top + b.height / 2);
      // What a piece carries slides along with it.
      for (const element of cargo ? [piece, cargo] : [piece]) {
        element.classList.add('flying');
        // `translate` (not `transform`) so that a turned piece (a koma of the opponent) stays turned.
        const animation = element.animate([{ translate: `${dx}px ${dy}px` }, { translate: '0px 0px' }], {
          duration: FLIGHT_MS[boardOptions().flightSpeed],
          easing: 'cubic-bezier(0.25, 0.8, 0.35, 1)',
        });
        const done = (): void => element.classList.remove('flying');
        animation.onfinish = done;
        animation.oncancel = done;
        animations.push(animation);
      }
    }
    return () => {
      // Stopped half way (React runs effects twice in development): slide again next time.
      if (animations.some((animation) => animation.playState === 'running')) slid.current = null;
      for (const animation of animations) animation.cancel();
    };
  }, [flights]);
  const marksLast = boardOptions().lastMove;
  const mine = marksLast ? myLastSquares(view) : [];
  const checked = checkedSquare(
    view,
    info.pieces.filter((piece) => piece.royal).map((piece) => piece.id),
  );
  const blocker = view.collision?.blocker;
  /** The covered pieces a press turns up (banqi). */
  const flips = new Set(view.legal_moves.filter((move) => move.action === FLIP).map((move) => squareName(move.from)));
  const portals = portalsNow(info, view);
  const landings = portalLandings(view, portals, targets);
  const shifting = upcomingChanges(info, view);
  const aided = aidsBySquare(aids);
  const pointerDown = (event: ReactPointerEvent<HTMLButtonElement>, square: Square): void => {
    if (event.button !== 0 || !interactive || promotion) return;
    const isTarget = targets.some((move) => sameSquare(move.to, square));
    if (isTarget || !isOwnPiece(view, square)) {
      // A move by clicking its target, or a click elsewhere.
      onPress(square);
      return;
    }
    const wasSelected = selected !== null && sameSquare(selected, square);
    if (!wasSelected) onSelect(square);
    drag.current = {
      from: square,
      pointerId: event.pointerId,
      startX: event.clientX,
      startY: event.clientY,
      wasSelected,
      moving: false,
    };
    boardRef.current?.setPointerCapture(event.pointerId);
  };

  const boardPointerDown = (event: ReactPointerEvent<HTMLDivElement>): void => {
    closeTip();
    if (event.button === 2 && onMark) {
      const square = squareAt(event.clientX, event.clientY, view);
      if (!square) return;
      drawing.current = { from: square, pointerId: event.pointerId };
      setDrawTo({ from: square, to: square, mark: markFor(event, 'arrow') });
      boardRef.current?.setPointerCapture(event.pointerId);
      return;
    }
    if (event.button === 0) onClearMarks?.();
  };

  const startPress = (event: ReactPointerEvent<HTMLButtonElement>, square: Square): void => {
    endPress();
    // A square without a piece has only its tile to tell about.
    const explains = cellAt(view, square).type !== 'Piece' && hasNote(square);
    if ((!onLongPress && !explains) || event.pointerType === 'mouse') return;
    const timer = window.setTimeout(() => {
      press.current = null;
      if (explains) {
        setTip(square);
        return;
      }
      // The finger stays where it is: nothing is dragged once the piece opens.
      drag.current = null;
      setGhost(null);
      onLongPress?.(square);
    }, LONG_PRESS_MS);
    press.current = { timer, pointerId: event.pointerId, x: event.clientX, y: event.clientY };
  };

  const pointerMove = (event: ReactPointerEvent<HTMLDivElement>): void => {
    const held = press.current;
    if (
      held &&
      event.pointerId === held.pointerId &&
      Math.hypot(event.clientX - held.x, event.clientY - held.y) >= DRAG_THRESHOLD
    )
      endPress();
    const sketch = drawing.current;
    if (sketch && event.pointerId === sketch.pointerId) {
      const square = squareAt(event.clientX, event.clientY, view);
      const mark = markFor(event, 'arrow');
      if (square && !(drawTo && sameSquare(drawTo.to, square) && drawTo.mark === mark))
        setDrawTo({ from: sketch.from, to: square, mark });
      return;
    }
    const current = drag.current;
    const board = boardRef.current;
    if (!current || !board || event.pointerId !== current.pointerId) return;
    if (!current.moving && Math.hypot(event.clientX - current.startX, event.clientY - current.startY) < DRAG_THRESHOLD)
      return;
    current.moving = true;
    const rect = board.getBoundingClientRect();
    setGhost({ x: event.clientX - rect.left, y: event.clientY - rect.top, from: current.from });
  };

  const pointerUp = (event: ReactPointerEvent<HTMLDivElement>): void => {
    endPress();
    const sketch = drawing.current;
    if (sketch && event.pointerId === sketch.pointerId) {
      drawing.current = null;
      setDrawTo(null);
      boardRef.current?.releasePointerCapture(event.pointerId);
      const target = squareAt(event.clientX, event.clientY, view) ?? sketch.from;
      onMark?.(sketch.from, target, markFor(event, sameSquare(sketch.from, target) ? 'square' : 'arrow'));
      return;
    }
    const current = drag.current;
    if (!current || event.pointerId !== current.pointerId) return;
    drag.current = null;
    setGhost(null);
    boardRef.current?.releasePointerCapture(event.pointerId);
    if (current.moving) {
      const target = squareAt(event.clientX, event.clientY, view);
      if (target && !sameSquare(target, current.from)) onDrop(current.from, target);
    } else if (current.wasSelected) {
      onSelect(null);
    }
  };

  const pointerCancel = (): void => {
    endPress();
    drag.current = null;
    drawing.current = null;
    setGhost(null);
    setDrawTo(null);
  };

  /** An arrow, or a circle round the square when the move does not leave it (a suggested action). */
  const markShape = (from: Square, to: Square, mark: Mark | 'hint-other', key: string) => {
    const points = sameSquare(from, to) ? '' : arrowPoints(geometry, from, to);
    if (points) return <polygon key={key} className={`mark-${mark}`} points={points} />;
    const centre = geometry.centers.get(squareName(from));
    if (!centre) return null;
    const radius = 0.44 * Math.min(geometry.cellWidth * geometry.aspect, geometry.cellHeight);
    return (
      <circle
        key={key}
        className={`ring mark-${mark}`}
        cx={centre.x * geometry.aspect}
        cy={centre.y}
        r={radius}
        strokeWidth={radius * 0.16}
      />
    );
  };
  const marks = [
    ...arrows.map((arrow) =>
      markShape(arrow.from, arrow.to, arrow.mark, `a-${squareName(arrow.from)}-${squareName(arrow.to)}`),
    ),
    ...hintOthers.map((line, index) => markShape(line.mv.from, line.mv.to, 'hint-other', `hint-${index}`)),
    hint ? markShape(hint.from, hint.to, 'hint', 'hint') : null,
    // A press that has not left its square yet colours the square when let go: nothing to draw.
    drawTo && !sameSquare(drawTo.from, drawTo.to) ? markShape(drawTo.from, drawTo.to, drawTo.mark, 'drawing') : null,
  ].filter((shape) => shape !== null);

  const squareSize = boardGeometry(info, bottom).cellWidth;
  const placement = promotion
    ? spots
      ? { column: round ? (100 / squareSize - 1) / 2 : Math.floor(view.width / 2), fromTop: false }
      : promotionPlacement(view, promotion.to, rows)
    : null;
  const promotedCell = promotion ? cellAt(view, promotion.from) : null;
  const chooser = promotion?.units ? unitPlacement(rows, promotion.to) : null;
  // What lies on the square pointed at: gone with the tile itself, and while something is chosen.
  const tipNotes = tip && !ghost && !promotion && !drawTo ? groundNotes(info, view, tip, bottom) : [];
  const tipAt = tip ? geometry.centers.get(squareName(tip)) : undefined;
  // Both ends of the portal it is about.
  const joined = tipNotes.flatMap((note) => note.portals);

  return (
    <div
      ref={boardRef}
      className={`board${placed.shape ? ` ${placed.shape}` : ''}${native ? ` ${native}` : ''}${info.counted_files ? ' counted' : ''}${ghost ? ' dragging' : ''}`}
      role="grid"
      aria-label={strings.boardLabel}
      data-variant={info.id}
      style={placed.board as CSSProperties}
      onPointerDown={boardPointerDown}
      onContextMenu={(event) => event.preventDefault()}
      onPointerMove={pointerMove}
      onPointerUp={pointerUp}
      onPointerCancel={pointerCancel}
      onPointerLeave={(event) => {
        // A finger that is lifted leaves the board: what it asked for stays to be read.
        if (event.pointerType === 'mouse') closeTip();
        onHover?.(null);
      }}
    >
      <ShapeLines info={info} bottom={bottom} hole={(square) => isHole(info, view, square)} />
      <PointLines info={info} bottom={bottom} />
      {rows.map((row, rowIndex) =>
        row.map((square, columnIndex) => {
          const name = squareName(square);
          const label = labels?.get(name);
          const cell = cellAt(view, square);
          const tile = info.tiles[tileAt(view, square)];
          const hasTile = tile !== undefined && tile !== info.tiles[0];
          const portal = portalIndexAt(portals, square);
          const reaching = targets.filter((move) => sameSquare(move.to, square));
          const isTarget = reaching.length > 0;
          // Roadmap 23: the piece can only fire at this square, not go there.
          const fireOnly = isTarget && reaching.every((move) => move.action === FIRE);
          const classes = ['square', cellShade(info, square)];
          // The cut corners of a cross are not part of the board.
          if (round && isHole(info, view, square)) return null;
          if (!spots && isHole(info, view, square)) {
            return <span key={name} className="square hole" aria-hidden="true" />;
          }
          if (hasTile) classes.push('has-tile', `tile-${tile.id}`);
          for (const zone of zonesAt(info, square)) classes.push(`zone-${zone}`);
          const diagonals = palaceDiagonals(info, square);
          const upright = bottom === 'White' ? 1 : -1;
          const goal = goalAt(info, square, view.perspective);
          if (goal) classes.push(`goal-${goal}`);
          // The river: the far edge of White's side, wherever it is on screen.
          if (!kingdoms && riverAbove(info, square, hasTile ? tile.id : undefined))
            classes.push(bottom === 'White' ? 'river-top' : 'river-bottom');
          if (cell.type === 'Fog') classes.push('fog');
          if (mine.some((other) => sameSquare(other, square))) classes.push('last-mine');
          if (blocker && sameSquare(blocker, square)) classes.push('blocker');
          if (marksLast && checked && sameSquare(checked, square)) classes.push('check');
          if (cell.type === 'Piece' && cell.hidden) classes.push('ambush');
          if (marksLast && touches(view.opponent_last_move, square)) classes.push('last-opponent');
          const lost = view.lost.some((other) => sameSquare(other, square));
          if (lost) classes.push('lost');
          if (portal >= 0 && joined.includes(portal)) classes.push('joined');
          // A piece taken earlier in this chain: gone, but no jump may cross its square yet.
          const struck = view.continuation?.struck.some((other) => sameSquare(other, square)) ?? false;
          if (struck) classes.push('struck');
          if (selected && sameSquare(selected, square)) classes.push('selected');
          if (premoves.some((premove) => sameSquare(premove.from, square) || sameSquare(premove.to, square)))
            classes.push('premove');
          if (shifting.some((other) => sameSquare(other, square))) classes.push('shifting');
          // A target holding an enemy piece is a capture (a red square and a ring), one holding a
          // piece of your own a swap or a piece to join (dashed ring); an empty target gets a dot.
          if (isTarget) {
            classes.push(cell.type !== 'Piece' ? 'target' : cell.color === view.perspective ? 'swap' : 'capture');
          }
          if (fireOnly) classes.push('fire-only');
          // Where a piece sent into a portal comes out: a ring, or a capture ring around a victim.
          if (landings.some((other) => sameSquare(other, square))) {
            classes.push(cell.type === 'Piece' ? 'capture' : 'landing');
          }
          const captured = classes.includes('capture');
          const highlight = highlights.find((other) => sameSquare(other.square, square));
          // What the fog took back is only remembered where the fog still lies.
          const remembered = cell.type === 'Fog' ? aided.ghosts.get(name) : undefined;
          const aidLayers = aided.layers.get(name);
          if (highlight) classes.push('highlighted');
          if (ghost && sameSquare(ghost.from, square)) classes.push('drag-source');
          if (cell.type === 'Piece' && cell.color === view.perspective && interactive) classes.push('movable');
          if (interactive && flips.has(name)) classes.push('movable', 'flippable');

          const piece = cell.type === 'Piece' ? info.pieces.find((entry) => entry.id === cell.kind) : undefined;
          const cargo = cell.type === 'Piece' ? carriedAt(view, square) : [];
          // Face down until its first move; once the game is over the board shows what it was.
          const down = cell.type === 'Piece' && liesDown(view, square);
          const real = down ? reallyIs(view, square) : undefined;
          const realPiece = real ? info.pieces.find((entry) => entry.id === real) : undefined;
          if (real) classes.push('was-down');
          // Pieces of this square that have already moved in the turn going on.
          const spent =
            view.continuation?.deploy && sameSquare(view.continuation.square, square)
              ? [...view.continuation.spent]
              : [];
          const parts = [
            cell.type === 'Piece' && down && !real && info.covered
              ? strings.coveredPiece
              : cell.type === 'Piece'
                ? `${down ? strings.facedownPiece(piece ? localName(piece) : cell.kind) : piece ? localName(piece) : cell.kind} (${sideName(info, cell.color)}${cell.hidden ? `, ${strings.hiddenPiece}` : ''})`
                : cell.type === 'Fog'
                  ? strings.fogSquare
                  : strings.emptySquare,
          ];
          if (remembered) parts.push(strings.aidGhostSquare(kindNames(info, [remembered.kind]), remembered.age));
          if (aidLayers?.includes('danger')) parts.push(strings.aidDangerSquare);
          if (realPiece) parts.push(strings.facedownWas(localName(realPiece)));
          if (cargo.length > 0) parts.push(strings.carrying(kindNames(info, cargo)));
          if (hasTile) parts.push(localName(tile));
          if (fireOnly) parts.push(strings.fireSquare);
          if (lost) parts.push(strings.lostSquare);
          if (struck) parts.push(strings.struckSquare);
          const origin = promotedFrom(view, square);
          const originPiece = origin ? info.pieces.find((entry) => entry.id === origin) : undefined;
          const originText = origin ? strings.promotedMark(originPiece ? localName(originPiece) : origin) : undefined;
          if (originText) parts.push(originText);
          if (portal >= 0) parts.push(strings.portalSquare(portal + 1));
          return (
            <button
              key={name}
              type="button"
              className={classes.join(' ')}
              data-square={name}
              data-tile={hasTile ? tile.id : undefined}
              data-portal={portal >= 0 ? portal + 1 : undefined}
              style={(spots?.get(name) ?? { '--c': columnIndex, '--r': rowIndex }) as CSSProperties}
              aria-label={`${name}: ${parts.join(', ')}`}
              onPointerDown={(event) => {
                startPress(event, square);
                pointerDown(event, square);
              }}
              onPointerEnter={(event) => {
                if (event.pointerType === 'mouse') restOn(square);
                onHover?.(square);
              }}
              onClick={(event) => {
                // Mouse and touch are handled on pointer down; a click without a pointer is the keyboard.
                if (event.detail === 0) onPress(square);
              }}
            >
              {hasTile && (
                <span
                  className="terrain"
                  aria-hidden="true"
                  // A current of the three-kingdoms board points as the owner of that half sees it, one of
                  // a round board into the middle, out of it, or on to the next sector.
                  style={
                    (kingdoms || round) && tile.drift ? { rotate: `${halfTurn(info, square, bottom)}deg` } : undefined
                  }
                >
                  {tile.drift
                    ? driftArrow([tile.drift[0] * sideways(info), tile.drift[1]], kingdoms || round ? 'White' : bottom)
                    : tile.symbol}
                </span>
              )}
              {portal >= 0 && (
                <span
                  className={`portal portal-${portal % PORTAL_COLOURS}${portals[portal].one_way && sameSquare(portals[portal].b, square) ? ' portal-out' : ''}`}
                  aria-hidden="true"
                >
                  {cell.type === 'Piece' ? '' : portal + 1}
                </span>
              )}
              {/* Under a piece (roadmap 34: a portal may lie under the armies) its number goes to a corner. */}
              {portal >= 0 && cell.type === 'Piece' && (
                <span className={`portal-tag portal-${portal % PORTAL_COLOURS}`} aria-hidden="true">
                  {portal + 1}
                </span>
              )}
              {diagonals.length > 0 && (
                <svg className="palace-lines" viewBox="0 0 100 100" aria-hidden="true">
                  <path
                    d={diagonals
                      .map(
                        ([file, rank]) =>
                          `M50 50L${50 + 50 * file * upright * sideways(info)} ${50 - 50 * rank * upright}`,
                      )
                      .join('')}
                  />
                </svg>
              )}
              {classes.some((name) => name.startsWith('river-')) && <span className="river-line" aria-hidden="true" />}
              <span className="fog-layer" aria-hidden="true" />
              {captured && <span className="capture-tint" aria-hidden="true" />}
              {highlight && <span className={`highlight mark-${highlight.mark}`} aria-hidden="true" />}
              {aidLayers && <AidLayers layers={aidLayers} />}
              {remembered && (
                <GhostPiece info={info} ghost={remembered} flip={!kingdoms && remembered.color !== bottom} />
              )}
              {flash && sameSquare(flash.square, square) && (
                // Keyed by the ply, so that another use of the same square flashes again.
                <span key={flash.ply} className={`item-flash item-flash-${flash.effect}`} aria-hidden="true" />
              )}
              {label?.row && <span className="coord rank">{label.row}</span>}
              {label?.column && <span className="coord file">{label.column}</span>}
              {label?.near && <span className="coord count">{label.near}</span>}
              {label?.far && <span className="coord count far">{label.far}</span>}
              {cell.type === 'Piece' && (
                // The discs of the three kingdoms all stand upright: there is no single "far side".
                <PieceIcon
                  info={info}
                  kind={real ?? cell.kind}
                  color={cell.color}
                  hidden={cell.hidden}
                  flip={!kingdoms && cell.color !== bottom}
                  down={down && !real}
                />
              )}
              {real && <span className="was-down-mark" title={strings.facedownWasMark} aria-hidden="true" />}
              {cell.type === 'Piece' && cargo.length > 0 && (
                <span className="cargo" aria-hidden="true">
                  {cargo.map((kind, index) => {
                    const moved = spent.indexOf(kind);
                    if (moved >= 0) spent.splice(moved, 1);
                    return (
                      <span key={index} className={`cargo-piece${moved >= 0 ? ' spent' : ''}`} data-cargo={kind}>
                        <PieceIcon info={info} kind={kind} color={cell.color} />
                      </span>
                    );
                  })}
                </span>
              )}
              {fireOnly && <span className="crosshair" aria-hidden="true" />}
              {originText && cell.type === 'Piece' && (
                <span className="promoted-mark" title={originText} aria-hidden="true" />
              )}
            </button>
          );
        }),
      )}

      {marks.length > 0 && (
        <svg className="board-marks" viewBox={`0 0 ${geometry.aspect * 100} 100`} aria-hidden="true">
          {marks}
        </svg>
      )}

      {tipAt && tipNotes.length > 0 && (
        <div
          className="square-tip"
          role="tooltip"
          data-tip={tip ? squareName(tip) : undefined}
          style={{
            left: `${tipAt.x}%`,
            // As far to the left as the square is to the right: the note stays on the board.
            translate: `-${tipAt.x}% 0`,
            ...(tipAt.y < 50
              ? { top: `${tipAt.y + geometry.cellHeight * 0.6}%` }
              : { bottom: `${100 - tipAt.y + geometry.cellHeight * 0.6}%` }),
          }}
        >
          {tipNotes.map((note) => (
            <p key={note.id}>
              <GroundSwatch note={note} />
              <span>
                <strong>{note.name}</strong>
                {note.brief}
              </span>
            </p>
          ))}
        </div>
      )}

      {ghost &&
        (() => {
          const cell = cellAt(view, ghost.from);
          if (cell.type !== 'Piece') return null;
          return (
            <div
              className="drag-ghost"
              style={{ left: ghost.x, top: ghost.y, width: `${squareSize}%` }}
              aria-hidden="true"
            >
              <PieceIcon info={info} kind={cell.kind} color={cell.color} down={liesDown(view, ghost.from)} />
            </div>
          );
        })()}

      {promotion && chooser && (
        <div className="unit-chooser" role="dialog" aria-label={strings.unitTitle} style={chooser}>
          <p className="unit-title">{strings.unitTitle}</p>
          {unitOptions(view, promotion.options).map((option) => (
            <button
              key={moveName(option.move)}
              type="button"
              className="unit-option"
              data-unit={moveName(option.move)}
              onClick={() => onPromote(option.move)}
            >
              <span className="unit-art">
                <PieceIcon info={info} kind={option.kind} color={view.perspective} />
                {option.cargo.length > 0 && (
                  <span className="cargo" aria-hidden="true">
                    {option.cargo.map((kind, index) => (
                      <span key={index} className="cargo-piece">
                        <PieceIcon info={info} kind={kind} color={view.perspective} />
                      </span>
                    ))}
                  </span>
                )}
                {option.fire && <span className="crosshair" aria-hidden="true" />}
              </span>
              <span>{unitOptionText(info, view, option)}</span>
            </button>
          ))}
          {promotion.reselect && onReselect && (
            <button type="button" className="unit-option reselect" onClick={() => onReselect(promotion.to)}>
              <span className="unit-art">
                {(() => {
                  const cell = cellAt(view, promotion.to);
                  return cell.type === 'Piece' ? <PieceIcon info={info} kind={cell.kind} color={cell.color} /> : null;
                })()}
              </span>
              <span>
                {(() => {
                  const cell = cellAt(view, promotion.to);
                  return cell.type === 'Piece' ? strings.unitReselect(kindNames(info, [cell.kind])) : null;
                })()}
              </span>
            </button>
          )}
          <button type="button" className="unit-cancel" onClick={onCancelPromotion}>
            {strings.cancel}
          </button>
        </div>
      )}

      {promotion && placement && !promotion.units && (
        <div
          className={`promotion ${placement.fromTop ? 'from-top' : 'from-bottom'}`}
          role="dialog"
          aria-label={strings.promotionTitle}
          style={{ left: `${placement.column * squareSize}%`, width: `${squareSize}%` }}
        >
          {promotion.options.map((move) => {
            const kind = move.promotion ?? (promotedCell?.type === 'Piece' ? promotedCell.kind : '');
            const entry = info.pieces.find((piece) => piece.id === kind);
            const label = move.promotion ? (entry ? localName(entry) : kind) : strings.noPromotion;
            return (
              <button
                key={moveName(move)}
                type="button"
                className="promotion-option"
                data-promotion={move.promotion ?? 'none'}
                title={label}
                aria-label={label}
                onClick={() => onPromote(move)}
              >
                <PieceIcon info={info} kind={kind} color={view.perspective} />
                {!move.promotion && <span className="promotion-keep">=</span>}
              </button>
            );
          })}
          <button
            type="button"
            className="promotion-cancel"
            aria-label={strings.cancel}
            title={strings.cancel}
            onClick={onCancelPromotion}
          >
            ×
          </button>
        </div>
      )}
    </div>
  );
}
