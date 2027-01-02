// Endings to practise (roadmap 28): positions every player is taught, played on against the bot at
// its best. Each is a position of `NewGame.prepare`, so the host checks it like any other.
import type { Color, EndgameInfo, PlacedPiece, PositionDef, Square } from '../../../../shared/protocol/index';
import type { EndgameRun } from '../../shared/lib/progress';
import { strings } from '../../shared/i18n/strings';

export interface Drill {
  id: string;
  /** The kind of chess: a card of `games.ts`. */
  game: 'chess' | 'xiangqi';
  board: string;
  /** The side of the player. */
  color: Color;
  /** What the player has to reach. */
  goal: 'win' | 'draw';
  position: PositionDef;
  /** An ending of the themes (roadmap 47): what it is about and how hard it is; `id` is the host's. */
  theme?: string;
  rating?: number;
  /** Its place among those of its theme, 1 for the first. */
  number?: number;
}

/** What an ending is called. */
export function drillTitle(drill: Drill): string {
  return drill.theme === undefined ? strings.drillName(drill.id) : strings.endgameName(drill.theme, drill.number ?? 1);
}

/** Holding a draw for this many moves of one's own is a draw. */
export const HOLD_MOVES = 30;

/** The endings of the host as drills. */
export function themedDrills(endgames: readonly EndgameInfo[]): Drill[] {
  const count = new Map<string, number>();
  return [...endgames]
    .sort((a, b) => a.rating - b.rating)
    .map((ending) => {
      const number = (count.get(ending.theme) ?? 0) + 1;
      count.set(ending.theme, number);
      const { id, variant, theme, goal, color, rating, position } = ending;
      return { id, game: 'xiangqi', board: variant, color, goal, position, theme, rating, number };
    });
}

/** The next ending for a player of `rating`: the closest to it that is not done, or of all once they are. */
export function nextDrill(drills: readonly Drill[], done: readonly string[], rating: number): Drill | null {
  const fresh = drills.filter((entry) => !done.includes(entry.id));
  const from = fresh.length > 0 ? fresh : drills;
  const far = (entry: Drill): number => Math.abs((entry.rating ?? 0) - rating);
  return from.reduce<Drill | null>((best, entry) => (best === null || far(entry) < far(best) ? entry : best), null);
}

/** What the first ending of a run is worth, and how much more each one passed asks for. */
const RUN_FIRST = 800;
const RUN_STEP = 45;

/** The ending a run goes on with: the one not finished, else one not met yet that is as hard as it should be by now. */
export function runDrill(drills: readonly Drill[], run: EndgameRun | null): Drill | null {
  const current = run?.current && drills.find((entry) => entry.id === run.current);
  return current || nextDrill(drills, run?.met ?? [], RUN_FIRST + RUN_STEP * (run?.passed ?? 0));
}

function square(name: string): Square {
  return { file: name.charCodeAt(0) - 97, rank: Number(name.slice(1)) - 1 };
}

/** "king e1 queen d1" as the pieces of `color`. */
function side(color: Color, text: string): PlacedPiece[] {
  const words = text.split(' ');
  const out: PlacedPiece[] = [];
  for (let index = 0; index + 1 < words.length; index += 2)
    out.push({ square: square(words[index + 1]), color, piece: words[index] });
  return out;
}

function drill(
  id: string,
  game: Drill['game'],
  white: string,
  black: string,
  options: { color?: Color; goal?: 'draw'; first?: Color } = {},
): Drill {
  return {
    id,
    game,
    board: game === 'chess' ? 'square-8' : 'xiangqi',
    color: options.color ?? 'White',
    goal: options.goal ?? 'win',
    position: { pieces: [...side('White', white), ...side('Black', black)], to_move: options.first ?? 'White' },
  };
}

/** From the easiest to the hardest, chess first. */
export const DRILLS: readonly Drill[] = [
  drill('two-rooks', 'chess', 'king e1 rook a1 rook h1', 'king e5'),
  drill('queen', 'chess', 'king e1 queen d1', 'king e5'),
  drill('rook', 'chess', 'king e1 rook a1', 'king e5'),
  drill('pawn', 'chess', 'king e6 pawn e4', 'king e8'),
  drill('queen-pawn', 'chess', 'king a8 queen h8', 'king d2 pawn e2'),
  drill('lucena', 'chess', 'king g8 pawn g7 rook f1', 'king e7 rook h2'),
  drill('philidor', 'chess', 'king d5 pawn e5 rook h7', 'king e8 rook a6', {
    color: 'Black',
    goal: 'draw',
    first: 'Black',
  }),
  drill('queen-rook', 'chess', 'king e1 queen d1', 'king e5 rook f6'),
  drill('two-bishops', 'chess', 'king e1 bishop c1 bishop f1', 'king e5'),
  drill('bishop-knight', 'chess', 'king e1 bishop f1 knight b1', 'king e5'),
  drill('xq-soldier', 'xiangqi', 'general d1 soldier e8', 'general f9'),
  drill('xq-chariot', 'xiangqi', 'general d1 chariot a1', 'general e10 advisor d10 advisor f10'),
  drill('xq-horse', 'xiangqi', 'general d1 horse b1', 'general f9'),
];
