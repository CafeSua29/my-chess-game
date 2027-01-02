// The help of roadmap 64 for the game on the board: the enemy pieces kept in mind, the squares the
// enemy pieces in sight attack, where one of them can go, and what a move would show or put at
// risk. The host answers `Threats` and `Foresee` from the view of whoever asks, so nothing here
// can tell more than the board already shows.

import { useEffect, useRef, useState } from 'react';
import type { Color, Move, PlayerView, Square, VariantInfo } from '../../../../shared/protocol/index';
import { cellAt, liesDown, moveName, sameSide, sameSquare } from '../../shared/lib/logic';
import { type Mode, askFor } from '../../shared/lib/transport';
import { type Memory, remember } from './fogAids';

/** How long the pointer rests on a target before the host is asked what the move would show. */
const FORESEE_MS = 120;

/** A game somebody at this computer plays, as it stands. */
export interface PlayedGame {
  mode: Mode;
  info: VariantInfo;
  view: PlayerView;
}

/** What a move would change, as the host foresaw it from the view. */
export interface Foreseen {
  mv: Move;
  gains: Square[];
  losses: Square[];
  exposed: Square[];
}

/** Where an enemy piece in sight can go. */
export interface Reach {
  from: Square;
  squares: Square[];
}

/** An answer of the host: it holds for the view it was asked in, and for no other. */
interface Answer<T> {
  view: PlayerView;
  value: T;
}

export interface FogAids {
  /** What the player of the view remembers of this game; null while no help is drawn. */
  memory: Memory | null;
  dangerOn: boolean;
  toggleDanger: () => void;
  /** The squares under attack while that is shown (none until the host has answered); null when the
   * host could not tell. */
  danger: Square[] | null;
  reach: Reach | null;
  /** A press on a square with nothing picked up: true when an enemy piece stands there, and its
   * reach is shown (or put away, on the second press). */
  pressEnemy: (square: Square) => boolean;
  dropReach: () => void;
  foreseen: Foreseen | null;
  /** The move the pointer rests on, or null when it left. */
  pointAt: (mv: Move | null) => void;
  /** The enemy pieces in sight that could take a royal piece once `mv` is played. */
  exposedBy: (mv: Move) => Promise<Square[]>;
}

/** Whether a move can leave a royal piece to be taken: where that loses the game at once. */
export function guardsRoyals(info: Pick<VariantInfo, 'win'>): boolean {
  return info.win === 'capture_royal';
}

/**
 * `live`: the board shows this game as it stands, to somebody who plays in it, and nothing covers
 * it. `foresight`: the player wants to see what a move would show before playing it.
 */
export function useFogAids(game: PlayedGame | null, live: boolean, foresight: boolean): FogAids {
  const info = game?.info;
  const view = game?.view;
  const mode = game?.mode;

  // Each player at this computer has a memory of their own: the view changes hands with the screen.
  // It is brought up to date while rendering, so that no frame shows a view without its ghosts.
  const [memories, setMemories] = useState<{ info: VariantInfo; of: Partial<Record<Color, Memory>> } | null>(null);
  const known = memories !== null && memories.info === info ? memories.of : {};
  if (info?.fog && view && known[view.perspective]?.view !== view)
    setMemories({ info, of: { ...known, [view.perspective]: remember(info, known[view.perspective] ?? null, view) } });
  const kept = view ? known[view.perspective] : undefined;

  const [dangerOn, setDangerOn] = useState(false);
  const [danger, setDanger] = useState<Answer<Square[] | null> | null>(null);
  useEffect(() => {
    if (!dangerOn || !live || !view || !mode) return undefined;
    let wanted = true;
    void askFor(mode, { type: 'Threats' }).then((res) => {
      if (wanted) setDanger({ view, value: res.type === 'Threats' ? res.squares : null });
    });
    return () => {
      wanted = false;
    };
  }, [dangerOn, live, view, mode]);

  const [reach, setReach] = useState<Answer<Reach> | null>(null);
  const shownReach = live && reach !== null && reach.view === view ? reach.value : null;
  const pressEnemy = (square: Square): boolean => {
    if (!live || !game) return false;
    const cell = cellAt(game.view, square);
    // A piece that lies face down is turned up by a press, and has no kind to ask about.
    if (cell.type !== 'Piece' || sameSide(game.info, cell.color, game.view.perspective) || liesDown(game.view, square))
      return false;
    if (shownReach && sameSquare(shownReach.from, square)) {
      setReach(null);
      return true;
    }
    const asked = game.view;
    void askFor(game.mode, { type: 'Threats', of: square }).then((res) => {
      if (res.type === 'Threats') setReach({ view: asked, value: { from: square, squares: res.squares } });
    });
    return true;
  };

  const [foreseen, setForeseen] = useState<Answer<Foreseen> | null>(null);
  const shownForeseen = live && foreseen !== null && foreseen.view === view ? foreseen.value : null;
  const pointed = useRef<{ name: string; timer: number } | null>(null);
  useEffect(() => () => window.clearTimeout(pointed.current?.timer), []);
  const foresees = foresight && live && game !== null && (game.info.fog || guardsRoyals(game.info));
  const pointAt = (mv: Move | null): void => {
    const name = mv && foresees ? moveName(mv) : '';
    if ((pointed.current?.name ?? '') === name) return;
    window.clearTimeout(pointed.current?.timer);
    pointed.current = null;
    setForeseen(null);
    if (!mv || !foresees || !game) return;
    const asked = game;
    const timer = window.setTimeout(() => {
      void askFor(asked.mode, { type: 'Foresee', mv }).then((res) => {
        if (res.type === 'Foresight' && pointed.current?.name === name)
          setForeseen({ view: asked.view, value: { mv, gains: res.gains, losses: res.losses, exposed: res.exposed } });
      });
    }, FORESEE_MS);
    pointed.current = { name, timer };
  };

  const exposedBy = async (mv: Move): Promise<Square[]> => {
    if (!game || !guardsRoyals(game.info)) return [];
    if (shownForeseen && moveName(shownForeseen.mv) === moveName(mv)) return shownForeseen.exposed;
    const res = await askFor(game.mode, { type: 'Foresee', mv });
    return res.type === 'Foresight' ? res.exposed : [];
  };

  return {
    memory: live && kept !== undefined && kept.view === view ? kept : null,
    dangerOn,
    toggleDanger: () => setDangerOn((on) => !on),
    danger: dangerOn && live && danger !== null && danger.view === view ? danger.value : [],
    reach: shownReach,
    pressEnemy,
    dropReach: () => setReach(null),
    foreseen: shownForeseen,
    pointAt,
    exposedBy,
  };
}
