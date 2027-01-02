import type { PieceInfo, RuleInfo } from '../../../../shared/protocol/index';
import { letterOf } from './pieces';

/** How large a figure is: pawns are small, strong pieces large; draughts men lie flat, and the
 * pieces of Cờ Tư Lệnh are discs with their arm of service. */
export type ArtBody = 'small' | 'minor' | 'major' | 'royal' | 'none' | 'disc';

export interface Art {
  /** Key of the head (`HEAD_GLYPHS` in glyphs.ts), of a disc of draughts or of an arm of service (PieceArt.tsx). */
  icon: string;
  body: ArtBody;
  /** One or two letters on the plinth, so pieces sharing a head can be told apart. */
  badge: string;
}

/** Families drawn as the tokens of their own game rather than as figures. */
const TOKEN_FAMILIES = ['xiangqi', 'banqi', 'janggi', 'shogi'];

export function usesToken(family: string): boolean {
  return TOKEN_FAMILIES.includes(family);
}

const hasVector = (rule: RuleInfo, f: number, r: number): boolean =>
  rule.vectors.some(([vf, vr]) => Math.abs(vf) === f && Math.abs(vr) === r);

/** A head for a piece whose file names none: from what kind of piece it is and how it moves. */
export function guessIcon(piece: PieceInfo): string {
  if (piece.royal) return 'crown';
  if (piece.immobile) return 'wall';
  if (piece.teleports) return 'blink';
  const rules = piece.moves;
  if (rules.some((rule) => rule.kind === 'jump')) return 'checker';
  if (rules.some((rule) => rule.kind === 'hop')) return 'cannon';
  const slides = rules.filter((rule) => rule.kind === 'slide' && rule.max === 0);
  const straight = slides.some((rule) => hasVector(rule, 1, 0) || hasVector(rule, 0, 1));
  const diagonal = slides.some((rule) => hasVector(rule, 1, 1));
  if (straight && diagonal) return 'star';
  if (diagonal) return 'mitre';
  if (straight) return 'tower';
  if (rules.some((rule) => rule.kind === 'leap' && (hasVector(rule, 1, 2) || hasVector(rule, 2, 1)))) return 'horse';
  if (piece.value <= 160) return 'helmet';
  return 'gem';
}

export function bodyFor(piece: PieceInfo, icon: string): ArtBody {
  if (piece.family === 'commander') return 'disc';
  if (icon === 'checker' || icon === 'checker_king') return 'none';
  if (piece.royal) return 'royal';
  if (piece.value >= 700) return 'major';
  if (piece.value <= 160) return 'small';
  return 'minor';
}

/** Letters for the plinth: the glyph when it is Latin letters, otherwise its letter. */
export function badgeFor(piece: PieceInfo): string {
  if (/^[A-Za-z]{1,2}$/.test(piece.glyph)) return piece.glyph;
  return letterOf(piece);
}

/** The figure of a piece. `known` is the set of icon keys the library draws. */
export function artFor(piece: PieceInfo, known: readonly string[]): Art {
  const icon = piece.icon && known.includes(piece.icon) ? piece.icon : guessIcon(piece);
  return { icon, body: bodyFor(piece, icon), badge: badgeFor(piece) };
}
