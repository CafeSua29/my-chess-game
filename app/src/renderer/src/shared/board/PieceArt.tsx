import type { ReactNode } from 'react';
import type { ArtBody } from './art';
import { type Glyph, HEAD_GLYPHS } from './glyphs';

/**
 * Figures for every piece that is neither one of the six chess pieces nor a token of its own
 * game (xiangqi, janggi, shogi): a drawing from `glyphs.ts` on a plinth that carries the letters of
 * the piece. Everything is drawn in a 100 × 100 box like the chess pieces. Shapes take `--fill` and
 * `--stroke`; lines inside them take `--detail`, which stands out on either colour.
 */

/** A regular star with `points` tips around (cx, cy). */
function star(cx: number, cy: number, points: number, outer: number, inner: number, turn = -90): string {
  const parts: string[] = [];
  for (let index = 0; index < points * 2; index += 1) {
    const radius = index % 2 === 0 ? outer : inner;
    const angle = ((turn + (index * 180) / points) * Math.PI) / 180;
    parts.push(`${(cx + radius * Math.cos(angle)).toFixed(1)} ${(cy + radius * Math.sin(angle)).toFixed(1)}`);
  }
  return `M${parts.join('L')}Z`;
}

/** A cog with `teeth` square teeth around (cx, cy). */
function cog(cx: number, cy: number, teeth: number, outer: number, inner: number): string {
  const parts: string[] = [];
  const step = 360 / teeth;
  for (let index = 0; index < teeth; index += 1) {
    for (const [radius, share] of [
      [inner, -0.3],
      [outer, -0.2],
      [outer, 0.2],
      [inner, 0.3],
    ]) {
      const angle = ((index + share) * step * Math.PI) / 180;
      parts.push(`${(cx + radius * Math.cos(angle)).toFixed(1)} ${(cy + radius * Math.sin(angle)).toFixed(1)}`);
    }
  }
  return `M${parts.join('L')}Z`;
}

const SHOULDERS = 'M22 78C23 68 33 64 42 63H58C67 64 77 68 78 78C71 84 60 87 50 87C40 87 29 84 22 78Z';

/**
 * The arms of service of Cờ Tư Lệnh (roadmap 23): a silhouette on a disc, as on the pieces of the
 * real game, inside the circle of radius 36 around the middle. `emblem` is filled with the colour
 * that stands out, `emblem-cut` and `emblem-hole` with the colour of the disc.
 */
const EMBLEMS: Record<string, ReactNode> = {
  commander: (
    <>
      <path className="emblem" d={star(50, 42, 5, 27, 11)} />
      <rect className="emblem" x="30" y="68" width="40" height="5.5" rx="1.5" />
      <rect className="emblem" x="36" y="77" width="28" height="5.5" rx="1.5" />
    </>
  ),
  infantry: (
    <>
      <path className="emblem" d="M23 43C23 27 34 17 50 17C66 17 77 27 77 43L81 48H19Z" />
      <path className="emblem" d="M35 51H65V55C65 64 59 70 50 70C41 70 35 64 35 55Z" />
      <path className="emblem" d={SHOULDERS} />
      <path className="emblem-cut" d="M29 41H71M42 64L50 72L58 64" />
    </>
  ),
  militia: (
    <>
      <path className="emblem" d="M50 15L84 46C68 52 32 52 16 46Z" />
      <path className="emblem" d="M37 52C45 54 55 54 63 52V56C63 64 58 70 50 70C42 70 37 64 37 56Z" />
      <path className="emblem" d={SHOULDERS} />
      <path className="emblem-cut" d="M50 22L35 45M50 22L65 45M42 64L50 72L58 64" />
    </>
  ),
  engineer: (
    <>
      <path className="emblem" d={cog(50, 50, 9, 35, 26)} />
      <circle className="emblem-hole" cx="50" cy="50" r="17" />
      <path
        className="emblem"
        d="M41 69L52 46C49 41 50 35 56 32L56 40L62 42L67 37C70 43 66 50 59 50L49 72C47 76 39 73 41 69Z"
      />
    </>
  ),
  tank: (
    <>
      <path className="emblem" d="M56 37H89V42.5H56Z" />
      <path className="emblem" d="M33 51V44C33 37 37 33 43 33H56C62 33 66 37 66 44V51Z" />
      <path className="emblem" d="M18 53H80L75 63H22Z" />
      <rect className="emblem" x="15" y="61" width="69" height="17" rx="8.5" />
      <circle className="emblem-hole" cx="26" cy="69.5" r="4" />
      <circle className="emblem-hole" cx="38" cy="69.5" r="4" />
      <circle className="emblem-hole" cx="50" cy="69.5" r="4" />
      <circle className="emblem-hole" cx="62" cy="69.5" r="4" />
      <circle className="emblem-hole" cx="74" cy="69.5" r="4" />
    </>
  ),
  artillery: (
    <>
      <path className="emblem" d="M31 49L80 21L85 30L37 58Z" />
      <path className="emblem" d="M42 58L14 76L18 82L50 66Z" />
      <circle className="emblem" cx="48" cy="62" r="16" />
      <path className="emblem-cut" d="M48 50V74M36 62H60M39.5 53.5L56.5 70.5M56.5 53.5L39.5 70.5" />
      <circle className="emblem" cx="48" cy="62" r="4.5" />
    </>
  ),
  anti_air: (
    <>
      <path className="emblem" d="M38 57L55 13L60.5 15L44 59Z" />
      <path className="emblem" d="M49 61L66 17L71.5 19L55 63Z" />
      <path className="emblem" d="M34 53L62 64L58 73L30 62Z" />
      <path className="emblem" d="M46 66L58 70L70 86H60L51 74L40 86H30Z" />
      <circle className="emblem" cx="28" cy="27" r="4.5" />
      <circle className="emblem" cx="38" cy="18" r="3" />
      <circle className="emblem" cx="22" cy="39" r="3" />
    </>
  ),
  missile: (
    <>
      <path className="emblem" d="M50 12C59 22 62 32 62 43V66H38V43C38 32 41 22 50 12Z" />
      <path className="emblem" d="M36 48L24 64V75L36 68Z" />
      <path className="emblem" d="M64 48L76 64V75L64 68Z" />
      <path className="emblem" d="M43 70H57L54 80L50 88L46 80Z" />
      <circle className="emblem-hole" cx="50" cy="37" r="5.5" />
      <path className="emblem-cut" d="M38 57H62" />
    </>
  ),
  air_force: (
    <path
      className="emblem"
      d="M50 12C54 12 56 19 56 27V37L86 57V65L56 56V70L67 79V84L50 80L33 84V79L44 70V56L14 65V57L44 37V27C44 19 46 12 50 12Z"
    />
  ),
  navy: (
    <>
      <path className="emblem" d="M12 58H88L77 75H24Z" />
      <path className="emblem" d="M30 55V45H62V55Z" />
      <path className="emblem" d="M40 43V31H55V43Z" />
      <path className="emblem" d="M46 29V14H49V29Z" />
      <path className="emblem" d="M49 14L63 19L49 24Z" />
      <path className="emblem" d="M65 55V49H70L84 43L86 47L74 53V55Z" />
      <path className="emblem-cut" d="M22 66H79M43 37H52" />
      <path
        className="emblem"
        d="M26 80C32 77 36 77 41 80C46 83 52 83 57 80C62 77 68 77 74 80L71 84C66 82 63 82 58 84.5C52 87 47 87 41 84.5C36 82 33 82 29 84Z"
      />
    </>
  ),
  headquarters: (
    <>
      <path className="emblem" d="M47 14H50.5V38H47Z" />
      <path className="emblem" d="M50 14L73 21.5L50 29Z" />
      <path className="emblem" d="M17 55L49 35L83 55V60H17Z" />
      <path className="emblem" d="M23 62H77V79H23Z" />
      <path className="emblem-hole" d="M43 79V68C43 64 57 64 57 68V79Z" />
      <path className="emblem-cut" d="M31 67V74M69 67V74" />
    </>
  ),
};

/** The icons of draughts: a man, and a king. They are discs seen from above, with no head. */
const DISCS = ['checker', 'checker_king'] as const;

/** The icon of a hero: the arm of service with this at the end, drawn with a gold ring and star. */
const HERO = '_hero';

/** Every icon key a piece file may name. The Commander is the one piece with no hero. */
export const ICON_KEYS = [
  ...Object.keys(HEAD_GLYPHS),
  ...DISCS,
  ...Object.keys(EMBLEMS),
  ...Object.keys(EMBLEMS)
    .filter((key) => key !== 'commander')
    .map((key) => key + HERO),
];

/** A piece of Cờ Tư Lệnh: a disc with its arm of service. */
function Roundel({ icon }: { icon: string }) {
  const hero = icon.endsWith(HERO);
  return (
    <>
      <circle cx="50" cy="50" r="46" />
      <circle className={hero ? 'hero-ring' : 'detail-line thin'} cx="50" cy="50" r="41" />
      {EMBLEMS[hero ? icon.slice(0, -HERO.length) : icon]}
      {hero && <path className="hero-star" d={star(82, 18, 5, 18, 7.5)} />}
    </>
  );
}

/** Draughts men are flat discs seen from above, not figures: their own game's model. A king is two
 * men on top of each other with a crown on the upper one. */
function Disc({ crowned }: { crowned: boolean }) {
  const layer = (y: number) => (
    <>
      <path d={`M12 ${y}V${y + 12}A38 26 0 0 0 88 ${y + 12}V${y}Z`} />
      <ellipse cx="50" cy={y} rx="38" ry="26" />
      <ellipse className="detail-line thin" cx="50" cy={y} rx="27" ry="17.5" />
    </>
  );
  if (!crowned) return layer(45);
  return (
    <>
      {layer(53)}
      {layer(38)}
      <path className="detail-dot" d="M36 48L33 31L42 38L50 26L58 38L67 31L64 48Z" />
    </>
  );
}

/**
 * A drawing: its silhouette in the colour of the details, edged with the stroke, and the drawing
 * itself on top, so that the holes of the drawing are lines inside the piece.
 */
export function GlyphArt({ glyph }: { glyph: Glyph }) {
  return (
    <>
      <path className="glyph-shape" d={glyph.shape} />
      <path className="glyph-art" d={glyph.art} />
    </>
  );
}

/** Where the heads of `glyphs.ts` stand: the bottom of their box, and its middle. */
const HEAD_FOOT = 78;
const HEAD_MIDDLE = 40;

/** The plinth of a figure and the size of the head on it: pawns are small, a king stands wide. */
const PLINTHS: Record<Exclude<ArtBody, 'none' | 'disc'>, { width: number; scale: number }> = {
  small: { width: 44, scale: 0.8 },
  minor: { width: 54, scale: 0.92 },
  major: { width: 60, scale: 1 },
  royal: { width: 72, scale: 1 },
};

const headOf = (icon: string): Glyph => HEAD_GLYPHS[icon] ?? HEAD_GLYPHS.gem;

/** The head of a figure alone, filling the picture: the faces of the bots. */
export function Emblem({ icon }: { icon: string }) {
  return (
    <g transform={`translate(50 50) scale(1.15) translate(-50 ${-HEAD_MIDDLE})`}>
      <path className="halo" d={headOf(icon).shape} />
      <GlyphArt glyph={headOf(icon)} />
    </g>
  );
}

/** The figure of a piece: plinth, head and the badge letters on the plinth. */
export function PieceFigure({ icon, body, badge }: { icon: string; body: ArtBody; badge: string }) {
  if (body === 'disc') return <Roundel icon={icon} />;
  if (body === 'none') return <Disc crowned={icon === DISCS[1]} />;
  const { width, scale } = PLINTHS[body];
  const glyph = headOf(icon);
  const head = `translate(50 ${HEAD_FOOT}) scale(${scale}) translate(-50 ${-HEAD_FOOT})`;
  const plinth = { x: 50 - width / 2, y: HEAD_FOOT + 1, width, height: 16, rx: 4 };
  return (
    <>
      <path className="halo" d={glyph.shape} transform={head} />
      <rect className="halo" {...plinth} />
      <rect className="plinth" {...plinth} />
      <g transform={head}>
        <GlyphArt glyph={glyph} />
      </g>
      {badge && (
        <text className="badge" x="50" y={HEAD_FOOT + 13.5} textAnchor="middle">
          {badge}
        </text>
      )}
    </>
  );
}
