// Races and classes (roadmap 52): an army that starts with enough different pieces of one has the
// bonuses of its tiers. The host counts the armies of a game and of a run; here is how that is
// shown, and a count while an army is still being put together, which the host makes again.
import type {
  Color,
  Ground,
  GroundTiers,
  PieceInfo,
  Synergy,
  TraitCount,
  TraitInfo,
  VariantInfo,
} from '../../../../shared/protocol/index';
import { baseKind } from '../board/pieces';

/** A race or class of an army, with how far it is. */
export interface TraitRow {
  info: TraitInfo;
  /** How many different pieces count. */
  count: number;
  pieces: string[];
  /** Tiers reached. */
  reached: number;
  /** What the next tier takes; null when there is none. */
  next: number | null;
}

/** The rows of an army in the order of `counts`, which has the highest tiers first. */
export function traitRows(traits: readonly TraitInfo[], counts: readonly TraitCount[]): TraitRow[] {
  return counts.flatMap((count) => {
    const info = traits.find((entry) => entry.id === count.id);
    if (!info) return [];
    return [
      {
        info,
        count: count.pieces.length,
        pieces: count.pieces,
        reached: count.reached,
        next: info.tiers[count.reached]?.count ?? null,
      },
    ];
  });
}

/**
 * The tiers of `info` by the boards they count on, those of an ordinary board first; with `grounds`
 * only what counts there. A board that is not named has the tiers of an ordinary one, but for
 * hexagons, whose pieces are others.
 */
export function laddersOf(info: TraitInfo, grounds?: readonly Ground[]): GroundTiers[] {
  const own = info.elsewhere ?? [];
  const ordinary = (ground: Ground) => ground !== 'hexagon' && !own.some((ladder) => ladder.ground === ground);
  const usual: GroundTiers = { ground: 'square', tiers: info.tiers };
  if (!grounds) return [usual, ...own];
  return [...(grounds.some(ordinary) ? [usual] : []), ...own.filter((ladder) => grounds.includes(ladder.ground))];
}

/** What an army of `kinds` adds up to, as the host will count it. */
export function countTraits(
  traits: readonly TraitInfo[],
  kinds: readonly { id: string; traits?: readonly string[] }[],
): TraitCount[] {
  const counts = traits.flatMap((info) => {
    const pieces = [
      ...new Set(kinds.filter((kind) => kind.traits?.includes(info.id)).map((kind) => baseKind(kind.id))),
    ];
    return pieces.length > 0
      ? [{ id: info.id, pieces, reached: info.tiers.filter((tier) => tier.count <= pieces.length).length }]
      : [];
  });
  return counts.sort((a, b) => b.reached - a.reached || b.pieces.length - a.pieces.length);
}

/** The races and classes that `piece` would lift to their next tier if it joined an army of `counts`. */
export function liftedBy(
  traits: readonly TraitInfo[],
  counts: readonly TraitCount[],
  piece: Pick<PieceInfo, 'id'> & { traits?: readonly string[] },
): TraitInfo[] {
  return traits.filter((info) => {
    if (!piece.traits?.includes(info.id)) return false;
    const count = counts.find((entry) => entry.id === info.id);
    if (count?.pieces.includes(baseKind(piece.id))) return false;
    const held = count?.pieces.length ?? 0;
    return info.tiers.some((tier) => tier.count === held + 1);
  });
}

/** The army of `color`; empty where nothing is counted. */
export function armyTraits(synergy: Synergy | undefined, players: readonly Color[], color: Color): TraitRow[] {
  const counts = synergy?.armies[players.indexOf(color)];
  return synergy && counts ? traitRows(synergy.traits, counts) : [];
}

/** Whether `kind` is a piece as it is after its first capture, when a tier of its army makes it stronger. */
export function isVeteran(info: Pick<VariantInfo, 'pieces' | 'synergy'>, kind: string): boolean {
  if (!info.synergy) return false;
  const base = baseKind(kind);
  return info.pieces.some(
    (piece) => piece.promotes_on_capture === kind && piece.id !== kind && baseKind(piece.id) === base,
  );
}
