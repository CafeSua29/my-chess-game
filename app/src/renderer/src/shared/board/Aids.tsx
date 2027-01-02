// Help drawn over the squares of a board (roadmap 64). The board only draws it: all of it was worked
// out, by the host or from the views of the game, from what the board shows anyway.

import type { Color, Square, VariantInfo } from '../../../../shared/protocol/index';
import { squareName } from '../lib/logic';
import { PieceIcon } from './PieceIcon';

/** An enemy piece where it was last seen, `age` turns ago. */
export interface BoardGhost {
  square: Square;
  kind: string;
  color: Color;
  age: number;
}

export interface BoardAids {
  /** Drawn pale, on squares in the fog only. */
  ghosts: readonly BoardGhost[];
  /** Squares where an enemy piece in sight could take. */
  danger: readonly Square[];
  /** Where the enemy piece pointed out can go. */
  reach: readonly Square[];
  /** What the move pointed at would bring into sight, and what it would lose sight of. */
  gains: readonly Square[];
  losses: readonly Square[];
  /** The enemy pieces that could take a royal piece after that move. */
  exposed: readonly Square[];
}

/** The layers a square can get, in the order they are stacked. */
const LAYERS = ['danger', 'loss', 'gain', 'reach', 'exposed'] as const;
export type AidLayer = (typeof LAYERS)[number];

/** The aids by the name of the square they lie on. */
export interface AidsBySquare {
  ghosts: Map<string, BoardGhost>;
  layers: Map<string, AidLayer[]>;
}

export function aidsBySquare(aids: BoardAids | null | undefined): AidsBySquare {
  const layers = new Map<string, AidLayer[]>();
  if (!aids) return { ghosts: new Map(), layers };
  const squares: Record<AidLayer, readonly Square[]> = {
    danger: aids.danger,
    loss: aids.losses,
    gain: aids.gains,
    reach: aids.reach,
    exposed: aids.exposed,
  };
  for (const layer of LAYERS) {
    for (const square of squares[layer]) {
      const name = squareName(square);
      layers.set(name, [...(layers.get(name) ?? []), layer]);
    }
  }
  return { ghosts: new Map(aids.ghosts.map((ghost) => [squareName(ghost.square), ghost])), layers };
}

/** The coloured layers of one square: over the fog, under the piece. */
export function AidLayers({ layers }: { layers: readonly AidLayer[] }) {
  return layers.map((layer) => <span key={layer} className={`aid-layer aid-${layer}`} aria-hidden="true" />);
}

/** A piece the fog took back, where it was last seen. */
export function GhostPiece({ info, ghost, flip }: { info: VariantInfo; ghost: BoardGhost; flip: boolean }) {
  return (
    <span className="aid-ghost" data-ghost={ghost.kind} aria-hidden="true">
      <PieceIcon info={info} kind={ghost.kind} color={ghost.color} flip={flip} />
      {ghost.age > 0 && <span className="aid-ghost-age">{ghost.age}</span>}
    </span>
  );
}
