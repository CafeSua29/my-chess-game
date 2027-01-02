// What the board shows and plays when an item is used (roadmap 57): which square flashes, and the
// sound of each kind of item. The move itself is the host's; this only reads the views.
import type { ItemEffect, Move, PlayerView, Square, VariantInfo } from '../../../../shared/protocol/index';
import { type SoundKind, USE, moveName } from './logic';

/** An item that was just used: where, and what kind of thing it did there. */
export interface ItemFlash {
  square: Square;
  effect: ItemEffect['kind'];
  /** The ply it was used at: another use of the same square flashes again. */
  ply: number;
}

const ITEM_SOUNDS: Readonly<Record<ItemEffect['kind'], SoundKind>> = {
  summon: 'summon',
  strike: 'strike',
  tile: 'tile',
  transform: 'transform',
  charm: 'charm',
  haste: 'haste',
  blast: 'blast',
  hex: 'transform',
  // The royal piece and another change places, as in castling.
  swap: 'castle',
};

export function itemSound(effect: ItemEffect['kind']): SoundKind {
  return ITEM_SOUNDS[effect];
}

/**
 * The item used in the turn that led from `previous` to `next` in the same game: the opponent's
 * when the view shows their move, else the player's own. Null when no item was used, when the game
 * went back, and when another person sat down at the screen.
 */
export function itemUsed(info: VariantInfo, previous: PlayerView, next: PlayerView): ItemFlash | null {
  if (next.ply <= previous.ply || previous.perspective !== next.perspective) return null;
  const fresh = (move: Move | undefined, before: Move | undefined): Move | undefined =>
    move?.action === USE && (!before || moveName(before) !== moveName(move)) ? move : undefined;
  const use =
    fresh(next.opponent_last_move, previous.opponent_last_move) ?? fresh(next.my_last_move, previous.my_last_move);
  const item = use && info.items?.find((entry) => entry.id === use.promotion);
  return use && item ? { square: use.to, effect: item.effect.kind, ply: next.ply } : null;
}
