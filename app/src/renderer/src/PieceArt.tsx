import type { ReactNode } from 'react';
import type { ArtBody } from './art';

/**
 * Figures for every piece that is neither one of the six chess pieces nor a token of its own
 * game (xiangqi, janggi, shogi): a Staunton base and stem, and a head from the emblem library
 * below. Everything is drawn in a 100 × 100 box like the chess pieces; heads sit on the collar,
 * their bottom at y = 54. Shapes take `--fill` and `--stroke`; `detail-line` and `detail-dot`
 * take `--detail`, which stands out on either colour.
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

/** The knight-like head shared by the horse family, facing left. */
const HORSE = 'M34 54C34 46 38 42 44 38C40 38 35 40 32 43C28 45 24 44 23 41C22 37 23 34 26 31C31 25 34 20 37 16L36 8L42 13C45 11 49 10 53 11C64 13 70 24 70 38C70 45 69 50 68 54Z';
const HORSE_DETAILS = (
  <>
    <circle className="detail-dot" cx="39" cy="22" r="2.6" />
    <circle className="detail-dot" cx="25.5" cy="38" r="1.5" />
    <path className="detail-line thin" d="M57 16C63 21 66 30 66 40" />
  </>
);
const MITRE = 'M50 8C63 18 70 30 68 41C66 49 60 53 57 54H43C40 53 34 49 32 41C30 30 37 18 50 8Z';
const HELMET = 'M24 46C26 42 30 41 32 41C32 25 40 15 50 15C60 15 68 25 68 41C70 41 74 42 76 46C74 50 26 50 24 46Z';
const BIRD = 'M36 54C34 44 34 36 36 30C38 20 46 14 54 14C62 14 68 18 72 24L84 31L70 33C68 41 64 47 62 54Z';
const WING = 'M38 40C27 35 19 25 16 12C22 17 26 18 30 17C26 12 26 7 28 3C34 11 39 19 43 26Z';
const BALL_HEAD = <circle cx="50" cy="42" r="12" />;

export const HEADS: Record<string, ReactNode> = {
  tower: (
    <>
      <path d="M33 54L35 30H65L67 54Z" />
      <path d="M30 31V13H38V20H45V13H55V20H62V13H70V31Z" />
      <path className="detail-line" d="M38 43H62" />
    </>
  ),
  mitre: (
    <>
      <path d={MITRE} />
      <circle cx="50" cy="6" r="4.5" />
      <path className="detail-line" d="M57 23L45 38" />
    </>
  ),
  mitre_cross: (
    <>
      <path d={MITRE} />
      <circle cx="50" cy="6" r="4.5" />
      <path className="detail-line" d="M50 21V43M41 29H59" />
    </>
  ),
  crown: (
    <>
      <path d="M28 54L23 22L36 36L42 15L50 31L58 15L64 36L77 22L72 54Z" />
      <circle cx="23" cy="19" r="4.2" />
      <circle cx="42" cy="13" r="4.2" />
      <circle cx="58" cy="13" r="4.2" />
      <circle cx="77" cy="19" r="4.2" />
      <path className="detail-line" d="M31 46H69" />
    </>
  ),
  coronet: (
    <>
      {BALL_HEAD}
      <path d="M34 34L32 16L42 24L50 10L58 24L68 16L66 34Z" />
      <circle cx="50" cy="8" r="3.6" />
      <path className="detail-line thin" d="M36 29H64" />
    </>
  ),
  turban: (
    <>
      <path d="M28 44C28 28 38 18 50 18C62 18 72 28 72 44C72 50 66 54 50 54C34 54 28 50 28 44Z" />
      <path d="M50 19C46 15 46 10 50 5C54 10 54 15 50 19Z" />
      <path className="detail-line thin" d="M31 39C40 33 60 45 69 37M32 47C42 41 58 51 68 44" />
      <circle className="detail-dot" cx="50" cy="28" r="3.6" />
    </>
  ),
  helmet: (
    <>
      <path d="M38 47H62V54H38Z" />
      <path d={HELMET} />
      <path className="detail-line thin" d="M50 17V40" />
    </>
  ),
  helmet_plume: (
    <>
      <path d="M50 17C52 7 62 2 72 4C65 8 60 13 58 20Z" />
      <path d="M38 47H62V54H38Z" />
      <path d={HELMET} />
      <path className="detail-line thin" d="M36 36H64" />
    </>
  ),
  horned_helm: (
    <>
      <path d="M34 31C24 29 17 20 17 8C24 17 30 20 38 22Z" />
      <path d="M66 31C76 29 83 20 83 8C76 17 70 20 62 22Z" />
      <path d="M38 47H62V54H38Z" />
      <path d={HELMET} />
      <path className="detail-line thin" d="M50 17V40" />
    </>
  ),
  winged_helm: (
    <>
      <path d="M33 33C22 31 13 22 10 10C17 15 21 15 25 14C21 10 21 6 22 2C28 10 33 18 37 24Z" />
      <path d="M67 33C78 31 87 22 90 10C83 15 79 15 75 14C79 10 79 6 78 2C72 10 67 18 63 24Z" />
      <path d="M38 47H62V54H38Z" />
      <path d={HELMET} />
      <circle className="detail-dot" cx="50" cy="30" r="3.4" />
    </>
  ),
  cap: (
    <>
      <path d="M33 54C31 44 35 33 50 31C65 33 69 44 67 54Z" />
      <path d="M26 31C30 20 42 15 54 17C65 19 73 26 75 33C64 30 40 30 26 31Z" />
      <circle cx="54" cy="15" r="3.4" />
    </>
  ),
  horse: (
    <>
      <path d={HORSE} />
      {HORSE_DETAILS}
    </>
  ),
  horse_moon: (
    <>
      <path d={HORSE} />
      {HORSE_DETAILS}
      <path d="M80 4C72 5 68 13 72 21C64 20 60 10 65 5C68 2 75 1 80 4Z" />
    </>
  ),
  zebra: (
    <>
      <path d={HORSE} />
      {HORSE_DETAILS}
      <path className="detail-line thin" d="M48 13L46 21M56 14L52 25M63 19L57 31M68 29L61 39M69 41L63 48" />
    </>
  ),
  unicorn: (
    <>
      <path d="M38 15L24 1L43 11Z" />
      <path d={HORSE} />
      {HORSE_DETAILS}
    </>
  ),
  pegasus: (
    <>
      <path d={HORSE} />
      {HORSE_DETAILS}
      <path d="M58 40C66 30 75 27 86 28C80 32 82 34 78 38C83 40 80 45 73 45C69 48 64 47 60 45Z" />
    </>
  ),
  camel: (
    <>
      <path d="M40 54C42 44 44 34 42 26C38 26 30 26 26 24C21 22 21 15 26 13C30 11 36 11 42 11C49 11 53 15 55 22C57 31 58 43 61 54Z" />
      <path d="M44 12L47 5L50 11Z" />
      <circle className="detail-dot" cx="36" cy="16" r="2.4" />
      <path className="detail-line thin" d="M24 20H30" />
    </>
  ),
  giraffe: (
    <>
      <path d="M44 54C46 41 48 31 48 21C44 21 36 21 33 19C29 17 29 12 33 10C37 8 44 8 50 8C55 9 58 13 58 19C58 31 56 43 59 54Z" />
      <circle cx="45" cy="4" r="2.6" />
      <circle cx="53" cy="4" r="2.6" />
      <circle className="detail-dot" cx="40" cy="13" r="2" />
      <circle className="detail-dot" cx="53" cy="27" r="2.6" />
      <circle className="detail-dot" cx="52" cy="38" r="2.6" />
      <circle className="detail-dot" cx="55" cy="48" r="2.2" />
    </>
  ),
  elephant: (
    <>
      <ellipse cx="30" cy="31" rx="11" ry="14" />
      <ellipse cx="70" cy="31" rx="11" ry="14" />
      <path d="M36 23C36 15 43 10 50 10C57 10 64 15 64 23C64 32 59 36 57 40V54H43V40C41 36 36 32 36 23Z" />
      <circle className="detail-dot" cx="44" cy="25" r="2.3" />
      <circle className="detail-dot" cx="56" cy="25" r="2.3" />
      <path className="detail-line thin" d="M44 41C42 45 39 47 34 47M56 41C58 45 61 47 66 47" />
    </>
  ),
  bull: (
    <>
      <path d="M35 26C25 24 18 16 18 6C24 14 30 16 38 18Z" />
      <path d="M65 26C75 24 82 16 82 6C76 14 70 16 62 18Z" />
      <path d="M34 21C34 16 41 14 50 14C59 14 66 16 66 21C66 33 62 41 60 54H40C38 41 34 33 34 21Z" />
      <circle className="detail-dot" cx="42" cy="27" r="2.4" />
      <circle className="detail-dot" cx="58" cy="27" r="2.4" />
      <circle className="detail-dot" cx="45" cy="47" r="2" />
      <circle className="detail-dot" cx="55" cy="47" r="2" />
    </>
  ),
  lion: (
    <>
      <path d={star(50, 32, 14, 24, 18)} />
      <circle cx="50" cy="33" r="13" />
      <circle className="detail-dot" cx="45" cy="30" r="2.2" />
      <circle className="detail-dot" cx="55" cy="30" r="2.2" />
      <path className="detail-line thin" d="M46 38L50 41L54 38M50 41V44" />
    </>
  ),
  cat: (
    <>
      <path d="M32 54C30 44 30 34 32 26L30 9L42 19C46 18 54 18 58 19L70 9L68 26C70 34 70 44 68 54Z" />
      <path className="detail-line thin" d="M39 31L45 33M61 31L55 33M50 40V43M36 43L46 41M64 43L54 41" />
      <circle className="detail-dot" cx="50" cy="39" r="2" />
    </>
  ),
  bird: (
    <>
      <path d={BIRD} />
      <circle className="detail-dot" cx="58" cy="24" r="2.6" />
      <path className="detail-line thin" d="M72 31H60M44 36C46 44 48 48 50 52" />
    </>
  ),
  griffon: (
    <>
      <path d={WING} />
      <path d={BIRD} />
      <circle className="detail-dot" cx="58" cy="24" r="2.6" />
      <path className="detail-line thin" d="M72 31H60" />
    </>
  ),
  dragon: (
    <>
      <path d={WING} />
      <path d="M45 21L38 5L51 18Z" />
      <path d="M34 54C32 44 32 36 36 28C40 20 48 16 56 16L60 8L63 16C68 18 72 22 74 28L85 32L76 36L83 41L70 41C66 45 62 49 62 54Z" />
      <circle className="detail-dot" cx="60" cy="26" r="2.6" />
      <path className="detail-line thin" d="M74 36H66M40 36C42 42 44 46 46 50" />
    </>
  ),
  grasshopper: (
    <>
      <path className="detail-line thin" d="M44 26C40 15 33 8 26 6M56 26C60 15 67 8 74 6" />
      <path d="M36 54C34 46 34 38 38 32C42 26 46 24 50 24C54 24 58 26 62 32C66 38 66 46 64 54Z" />
      <circle cx="39" cy="31" r="7" />
      <circle cx="61" cy="31" r="7" />
      <circle className="detail-dot" cx="39" cy="31" r="3" />
      <circle className="detail-dot" cx="61" cy="31" r="3" />
      <path className="detail-line thin" d="M44 46H56" />
    </>
  ),
  frog: (
    <>
      <path d="M25 50C23 40 30 30 40 28C44 27 56 27 60 28C70 30 77 40 75 50C73 55 27 55 25 50Z" />
      <circle cx="38" cy="26" r="8" />
      <circle cx="62" cy="26" r="8" />
      <circle className="detail-dot" cx="38" cy="25" r="3.2" />
      <circle className="detail-dot" cx="62" cy="25" r="3.2" />
      <path className="detail-line thin" d="M34 43C44 48 56 48 66 43" />
    </>
  ),
  crab: (
    <>
      <path d="M31 37C22 35 17 27 19 18L26 22L27 13C34 19 35 28 33 35Z" />
      <path d="M69 37C78 35 83 27 81 18L74 22L73 13C66 19 65 28 67 35Z" />
      <path className="detail-line thin" d="M44 34V26M56 34V26" />
      <ellipse cx="50" cy="43" rx="21" ry="11" />
      <circle cx="44" cy="25" r="3" />
      <circle cx="56" cy="25" r="3" />
      <path className="detail-line thin" d="M40 46C46 49 54 49 60 46" />
    </>
  ),
  squirrel: (
    <>
      <path d="M58 54C73 50 82 38 78 24C75 13 67 7 58 9C65 13 67 19 65 25C61 21 55 21 53 27C51 35 57 42 55 54Z" />
      <path d="M30 54C29 44 31 36 35 32L33 21L41 28C46 28 50 30 52 35C54 41 52 48 50 54Z" />
      <circle className="detail-dot" cx="41" cy="36" r="2.2" />
    </>
  ),
  snake: (
    <>
      <path d="M40 13L42 4L46 10L50 2L54 10L58 4L60 13Z" />
      <path d="M50 11C62 11 70 21 70 33C70 43 62 47 58 54H42C38 47 30 43 30 33C30 21 38 11 50 11Z" />
      <circle className="detail-dot" cx="43" cy="26" r="2.6" />
      <circle className="detail-dot" cx="57" cy="26" r="2.6" />
      <path className="detail-line thin" d="M50 34V41M50 41L46 45M50 41L54 45" />
    </>
  ),
  ghost: (
    <>
      <path d="M30 54V32C30 18 39 10 50 10C61 10 70 18 70 32V54L64 48L58 54L50 48L42 54L36 48Z" />
      <ellipse className="detail-dot" cx="43" cy="28" rx="3" ry="4.4" />
      <ellipse className="detail-dot" cx="57" cy="28" rx="3" ry="4.4" />
      <ellipse className="detail-dot" cx="50" cy="39" rx="3.4" ry="3.8" />
    </>
  ),
  skull: (
    <>
      <path d="M30 34C30 20 39 12 50 12C61 12 70 20 70 34C70 40 66 44 64 46V54H36V46C34 44 30 40 30 34Z" />
      <circle className="detail-dot" cx="42" cy="32" r="5" />
      <circle className="detail-dot" cx="58" cy="32" r="5" />
      <path className="detail-dot" d="M50 38L46.5 43.5H53.5Z" />
      <path className="detail-line thin" d="M43 48V54M50 48V54M57 48V54" />
    </>
  ),
  flame: (
    <>
      <path d="M50 5C57 15 69 22 69 38C69 48 61 54 50 54C39 54 31 48 31 38C31 30 35 25 40 21C40 29 44 31 46 31C44 21 46 13 50 5Z" />
      <path className="detail-line thin" d="M50 30C55 36 57 41 54 47" />
    </>
  ),
  bomb: (
    <>
      <circle cx="50" cy="38" r="16.5" />
      <rect x="43.5" y="17" width="13" height="8" rx="2" />
      <path className="detail-line thin" d="M52 17C54 11 60 9 65 11" />
      <path d={star(68, 9, 5, 6, 2.6)} />
      <path className="detail-line thin" d="M42 32C43 29 45 27 48 26" />
    </>
  ),
  cannon: (
    <>
      <path d="M22 31L70 17C75 16 78 20 77 25L75 31C74 34 71 36 68 36L25 41Z" />
      <circle cx="40" cy="42" r="11.5" />
      <circle className="detail-dot" cx="40" cy="42" r="4" />
      <path className="detail-line thin" d="M66 19L69 34" />
    </>
  ),
  siege: (
    <>
      <path d="M47 25L72 6L77 11L53 29Z" />
      <circle cx="77" cy="8" r="5" />
      <path d="M28 54L44 22H56L72 54H63L52 31H48L37 54Z" />
      <rect x="25" y="49" width="50" height="6" rx="2" />
      <circle className="detail-dot" cx="50" cy="26" r="2.6" />
    </>
  ),
  bow: (
    <>
      <path d="M33 8C53 17 53 47 33 56L38 56C59 46 59 18 38 8Z" />
      <path className="detail-line thin" d="M35 10V54" />
      <path className="detail-line thin" d="M26 32H72" />
      <path d="M71 27L81 32L71 37Z" />
      <path d="M26 32L20 27H25L30 32L25 37H20Z" />
    </>
  ),
  musket: (
    <>
      <path d="M30 46L72 8L77 12L37 51Z" />
      <path d="M22 53L31 42L39 50L30 58Z" />
      <path className="detail-line thin" d="M48 31L52 35" />
    </>
  ),
  crosshair: (
    <>
      <circle cx="50" cy="32" r="20" />
      <circle className="detail-line thin" cx="50" cy="32" r="11" />
      <path className="detail-line thin" d="M50 14V26M50 38V50M32 32H44M56 32H68" />
      <circle className="detail-dot" cx="50" cy="32" r="2.4" />
    </>
  ),
  spear: (
    <>
      <path d="M47 54V22H53V54Z" />
      <path d="M50 3L59 22H41Z" />
      <path d="M38 26H62V30H38Z" />
      <path className="detail-line thin" d="M50 9V19" />
    </>
  ),
  axe: (
    <>
      <path d="M47 54V8H53V54Z" />
      <path d="M53 12C65 8 76 13 78 24C76 33 65 38 53 33Z" />
      <path d="M47 15C39 13 33 17 33 24C33 29 39 31 47 29Z" />
      <path className="detail-line thin" d="M61 16C66 20 67 27 63 31" />
    </>
  ),
  club: (
    <>
      <path d="M44 54L46 27C41 23 39 16 41 11C44 4 56 4 59 11C61 16 59 23 54 27L56 54Z" />
      <circle className="detail-dot" cx="45" cy="13" r="1.8" />
      <circle className="detail-dot" cx="54" cy="11" r="1.8" />
      <circle className="detail-dot" cx="52" cy="20" r="1.8" />
      <circle className="detail-dot" cx="45" cy="21" r="1.8" />
    </>
  ),
  hammer: (
    <>
      <rect x="46.5" y="22" width="7" height="33" rx="2" />
      <rect x="28" y="9" width="44" height="15" rx="3" />
      <path className="detail-line thin" d="M36 13V20M64 13V20" />
    </>
  ),
  shield: (
    <>
      <path d="M29 11H71V30C71 42 61 50 50 55C39 50 29 42 29 30Z" />
      <path className="detail-line" d="M50 17V46M37 28H63" />
    </>
  ),
  flag: (
    <>
      <rect x="33" y="5" width="5.5" height="50" rx="2" />
      <path d="M38 7H74L65 18L74 29H38Z" />
      <circle cx="35.7" cy="5" r="3.4" />
      <path className="detail-line thin" d="M45 14L52 22M52 14L45 22" />
    </>
  ),
  drum: (
    <>
      <path className="detail-line thin" d="M36 18L24 4M64 18L76 4" />
      <path d="M30 26V47C30 54 70 54 70 47V26Z" />
      <ellipse cx="50" cy="26" rx="20" ry="7" />
      <path className="detail-line thin" d="M31 32L40 46L50 33L60 46L69 32" />
    </>
  ),
  eye: (
    <>
      <circle cx="50" cy="32" r="21" />
      <path className="detail-dot" d="M32 32C38 22 62 22 68 32C62 42 38 42 32 32Z" />
      <circle cx="50" cy="32" r="7" />
      <circle className="detail-dot" cx="50" cy="32" r="3" />
    </>
  ),
  gem: (
    <>
      <path d="M32 23L42 10H58L68 23L50 54Z" />
      <path className="detail-line thin" d="M32 23H68M42 10L46 23L50 54M58 10L54 23L50 54" />
    </>
  ),
  star: (
    <>
      <path d={star(50, 32, 5, 23, 10)} />
      <circle className="detail-dot" cx="50" cy="33" r="3.4" />
    </>
  ),
  swirl: (
    <>
      <circle cx="50" cy="32" r="21" />
      <path className="detail-line thin" d="M50 32C54 32 56 28 54 25C51 21 44 22 42 28C40 36 48 42 56 40C64 37 66 26 60 19C54 13 41 13 35 21" />
    </>
  ),
  blink: (
    <>
      <path d="M57 4L32 35H47L40 56L70 22H55Z" />
      <path d={star(28, 12, 4, 7, 2)} />
      <path d={star(73, 44, 4, 6, 1.8)} />
    </>
  ),
  wizard: (
    <>
      <path d="M34 48C38 34 45 20 57 5C57 18 62 34 66 48Z" />
      <path d="M22 50C32 45 68 45 78 50C72 55 28 55 22 50Z" />
      <path className="detail-dot" d={star(51, 32, 5, 5, 2.2)} />
      <circle className="detail-dot" cx="56" cy="18" r="1.8" />
    </>
  ),
  witch: (
    <>
      <path d="M34 48C38 36 42 25 50 19C56 14 63 12 72 14C64 17 59 23 57 31C58 37 62 43 66 48Z" />
      <path d="M22 50C32 45 68 45 78 50C72 55 28 55 22 50Z" />
      <path className="detail-line thin" d="M37 42H63" />
    </>
  ),
  hood: (
    <>
      <path d="M29 54C27 40 30 26 38 18C42 14 46 11 50 11C54 11 58 14 62 18C70 26 73 40 71 54Z" />
      <path className="detail-dot" d="M39 54C39 41 44 31 50 29C56 31 61 41 61 54Z" />
      <circle cx="45.5" cy="40" r="1.8" />
      <circle cx="54.5" cy="40" r="1.8" />
    </>
  ),
  mask: (
    <>
      <path d="M27 18C40 12 60 12 73 18C73 37 64 51 50 54C36 51 27 37 27 18Z" />
      <path className="detail-dot" d="M35 27C38 23 44 23 46 28C42 31 38 31 35 27Z" />
      <path className="detail-dot" d="M65 27C62 23 56 23 54 28C58 31 62 31 65 27Z" />
      <path className="detail-line thin" d="M40 41C45 46 55 46 60 41" />
    </>
  ),
  jester: (
    <>
      <path d="M31 48C27 35 24 26 17 18C28 20 34 28 38 34C40 22 44 14 50 7C56 14 60 22 62 34C66 28 72 20 83 18C76 26 73 35 69 48Z" />
      <circle cx="17" cy="18" r="4" />
      <circle cx="50" cy="6" r="4" />
      <circle cx="83" cy="18" r="4" />
      <rect x="30" y="46" width="40" height="8" rx="3" />
      <path className="detail-line thin" d="M50 18V40" />
    </>
  ),
  pilgrim: (
    <>
      <circle cx="50" cy="42" r="12" />
      <ellipse cx="50" cy="27" rx="27" ry="5.5" />
      <path d="M38 26C38 16 44 11 50 11C56 11 62 16 62 26Z" />
      <path className="detail-dot" d="M46 19C46 16 54 16 54 19C54 22 50 24 50 24C50 24 46 22 46 19Z" />
    </>
  ),
  pirate: (
    <>
      <circle cx="50" cy="44" r="11" />
      <path d="M21 30C33 21 67 21 79 30C70 37 62 33 50 40C38 33 30 37 21 30Z" />
      <path d="M33 27C35 15 43 10 50 10C57 10 65 15 67 27Z" />
      <path className="detail-dot" d="M46 18C46 15 54 15 54 18C54 21 52 22 50 22C48 22 46 21 46 18Z" />
      <path className="detail-line thin" d="M45 25L55 19M45 19L55 25" />
    </>
  ),
  plague: (
    <>
      <path d="M57 27L86 46L55 43Z" />
      <circle cx="46" cy="32" r="17" />
      <circle className="detail-dot" cx="45" cy="27" r="4.4" />
      <path d="M34 47H58V54H34Z" />
      <path d="M29 22C33 12 59 12 63 22Z" />
    </>
  ),
  lantern: (
    <>
      <path className="detail-line thin" d="M42 12C42 4 58 4 58 12" />
      <path d="M38 12H62L64 18H36Z" />
      <rect x="37" y="18" width="26" height="30" rx="4" />
      <path d="M36 48H64L62 54H38Z" />
      <path className="detail-dot" d="M50 24C54 29 56 33 54 38C52 42 48 42 46 38C44 33 46 29 50 24Z" />
    </>
  ),
  book: (
    <>
      <path d="M21 24C32 20 42 22 50 28C58 22 68 20 79 24V50C68 46 58 48 50 54C42 48 32 46 21 50Z" />
      <path className="detail-line thin" d="M50 28V54M27 30C33 29 39 30 44 33M27 37C33 36 39 37 44 40M56 33C61 30 67 29 73 30M56 40C61 37 67 36 73 37" />
    </>
  ),
  halo: (
    <>
      <circle cx="50" cy="40" r="14" />
      <path fillRule="evenodd" d="M34 15a16 5.5 0 1 0 32 0a16 5.5 0 1 0 -32 0ZM40 15a10 2.6 0 1 0 20 0a10 2.6 0 1 0 -20 0Z" />
      <path className="detail-line thin" d="M45 40H55" />
    </>
  ),
  bat: (
    <>
      <path d="M50 25C46 21 43 21 41 25C35 17 25 15 14 19C20 23 22 29 22 35C28 31 34 33 38 39C42 35 46 35 50 41C54 35 58 35 62 39C66 33 72 31 78 35C78 29 80 23 86 19C75 15 65 17 59 25C57 21 54 21 50 25Z" />
      <path d="M44 22L45 14L48 20H52L55 14L56 22Z" />
      <path d="M45 40H55V54H45Z" />
      <circle className="detail-dot" cx="47" cy="25" r="1.4" />
      <circle className="detail-dot" cx="53" cy="25" r="1.4" />
    </>
  ),
  golem: (
    <>
      <path d="M29 54V22L38 11H62L71 22V54Z" />
      <path className="detail-dot" d="M37 28H46V32H37ZM54 28H63V32H54Z" />
      <path className="detail-line thin" d="M40 44H60M58 14L54 22L58 26M34 46L38 50" />
    </>
  ),
  totem: (
    <>
      <path d="M34 15H20L25 24H34Z" />
      <path d="M66 15H80L75 24H66Z" />
      <rect x="34" y="6" width="32" height="49" rx="3" />
      <path className="detail-line thin" d="M34 30H66" />
      <circle className="detail-dot" cx="43" cy="17" r="2.6" />
      <circle className="detail-dot" cx="57" cy="17" r="2.6" />
      <path className="detail-dot" d="M44 38H56L50 47Z" />
    </>
  ),
  scarecrow: (
    <>
      <path d="M47 30H53V55H47Z" />
      <path d="M18 33H82V39H18Z" />
      <circle cx="50" cy="24" r="10" />
      <path d="M33 17L50 3L67 17Z" />
      <path className="detail-line thin" d="M45 23L47 25M55 23L53 25M44 29C48 31 52 31 56 29M18 33L14 30M18 39L14 42M82 33L86 30M82 39L86 42" />
    </>
  ),
  hydra: (
    <>
      <path d="M41 54C39 44 30 38 24 31L30 26C37 33 47 41 50 54Z" />
      <path d="M59 54C61 44 70 38 76 31L70 26C63 33 53 41 50 54Z" />
      <path d="M46 54V23H54V54Z" />
      <circle cx="24" cy="25" r="7.5" />
      <circle cx="50" cy="17" r="8.5" />
      <circle cx="76" cy="25" r="7.5" />
      <circle className="detail-dot" cx="21" cy="23" r="1.8" />
      <circle className="detail-dot" cx="47" cy="15" r="2" />
      <circle className="detail-dot" cx="53" cy="15" r="2" />
      <circle className="detail-dot" cx="79" cy="23" r="1.8" />
    </>
  ),
  kraken: (
    <>
      <path d="M36 33C31 43 24 47 17 45C23 52 33 51 39 43L41 54H47L45 34Z" />
      <path d="M64 33C69 43 76 47 83 45C77 52 67 51 61 43L59 54H53L55 34Z" />
      <path d="M31 35C31 20 39 10 50 10C61 10 69 20 69 35Z" />
      <circle className="detail-dot" cx="43" cy="26" r="3" />
      <circle className="detail-dot" cx="57" cy="26" r="3" />
    </>
  ),
  leaf: (
    <>
      <path d="M50 55C30 47 25 27 33 7C46 13 62 20 66 35C68 45 60 53 50 55Z" />
      <path className="detail-line thin" d="M50 55C46 40 42 26 34 9M45 36L56 32M42 26L51 20M48 46L60 44" />
    </>
  ),
  snowflake: (
    <>
      <path d={star(50, 31, 6, 23, 10, -90)} />
      <circle className="detail-dot" cx="50" cy="31" r="4.4" />
      <path className="detail-line thin" d="M50 12V22M50 40V50M33.5 21.5L42 26.5M58 35.5L66.5 40.5M33.5 40.5L42 35.5M58 26.5L66.5 21.5" />
    </>
  ),
  antlers: (
    <>
      <path d="M43 25C36 19 29 11 31 3L35 9L36 1L40 12C41 17 45 21 47 23Z" />
      <path d="M57 25C64 19 71 11 69 3L65 9L64 1L60 12C59 17 55 21 53 23Z" />
      <path d="M41 54C39 44 37 36 39 29C41 24 45 22 50 22C55 22 59 24 61 29C63 36 61 44 59 54Z" />
      <circle className="detail-dot" cx="45" cy="33" r="2.2" />
      <circle className="detail-dot" cx="55" cy="33" r="2.2" />
      <circle className="detail-dot" cx="50" cy="47" r="2.4" />
    </>
  ),
  egg: (
    <>
      <path d="M50 12C63 12 71 31 71 41C71 51 62 56 50 56C38 56 29 51 29 41C29 31 37 12 50 12Z" />
      <path className="detail-line thin" d="M34 38L40 33L46 39L52 32L58 38L66 33" />
    </>
  ),
  wall: (
    <>
      <path d="M25 54V17H33V12H42V17H58V12H67V17H75V54Z" />
      <path className="detail-line thin" d="M25 29H75M25 41H75M40 17V29M60 17V29M50 29V41M35 41V54M65 41V54" />
    </>
  ),
  shell: (
    <>
      <path d="M26 54C26 40 37 31 50 31C63 31 74 40 74 54Z" />
      <path className="detail-line thin" d="M50 33V54M40 35L44 54M60 35L56 54M32 42L38 54M68 42L62 54" />
    </>
  ),
  stupa: (
    <>
      <path d="M50 4L54 15C58 17 60 21 58 25C64 27 66 33 62 37C68 41 68 49 62 54H38C32 49 32 41 38 37C34 33 36 27 42 25C40 21 42 17 46 15Z" />
      <path className="detail-line thin" d="M43 25H57M39 37H61M40 46H60" />
    </>
  ),
  checker: null,
  checker_king: null,
};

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
      <path className="emblem" d="M41 69L52 46C49 41 50 35 56 32L56 40L62 42L67 37C70 43 66 50 59 50L49 72C47 76 39 73 41 69Z" />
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
      <path className="emblem" d="M26 80C32 77 36 77 41 80C46 83 52 83 57 80C62 77 68 77 74 80L71 84C66 82 63 82 58 84.5C52 87 47 87 41 84.5C36 82 33 82 29 84Z" />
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

/** The icon of a hero: the arm of service with this at the end, drawn with a gold ring and star. */
const HERO = '_hero';

/** Every icon key a piece file may name. The Commander is the one piece with no hero. */
export const ICON_KEYS = [
  ...Object.keys(HEADS),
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

const BODIES: Record<Exclude<ArtBody, 'none' | 'disc'>, { parts: ReactNode; head: string }> = {
  small: {
    parts: (
      <>
        <path d="M40 78C41 72 42 68 43 63H57C58 68 59 72 60 78Z" />
        <rect x="26" y="77" width="48" height="11" rx="5" />
        <rect x="36" y="57" width="28" height="7" rx="3.5" />
      </>
    ),
    head: 'translate(50 58) scale(0.74) translate(-50 -54)',
  },
  minor: {
    parts: (
      <>
        <path d="M36 78C38 71 40 66 42 60H58C60 66 62 71 64 78Z" />
        <rect x="22" y="77" width="56" height="11" rx="5" />
        <rect x="34" y="53" width="32" height="8" rx="4" />
      </>
    ),
    head: 'translate(50 54) scale(0.9) translate(-50 -54)',
  },
  major: {
    parts: (
      <>
        <path d="M33 78C35 70 38 65 40 60H60C62 65 65 70 67 78Z" />
        <rect x="20" y="77" width="60" height="11" rx="5" />
        <rect x="30" y="53" width="40" height="8" rx="4" />
      </>
    ),
    head: 'translate(50 54) scale(0.98) translate(-50 -54)',
  },
  royal: {
    parts: (
      <>
        <path d="M31 78C33 70 37 65 39 60H61C63 65 67 70 69 78Z" />
        <rect x="20" y="77" width="60" height="11" rx="5" />
        <rect x="27" y="68" width="46" height="6" rx="3" />
        <rect x="29" y="53" width="42" height="8" rx="4" />
      </>
    ),
    head: 'translate(50 54) scale(1.02) translate(-50 -54)',
  },
};

/** The head of a figure alone, filling the picture: the faces of the bots. */
export function Emblem({ icon }: { icon: string }) {
  return <g transform="translate(50 50) scale(1.5) translate(-50 -34)">{HEADS[icon] ?? HEADS.gem}</g>;
}

/** The figure of a piece: body, head and the badge letters on the stem. */
export function PieceFigure({ icon, body, badge }: { icon: string; body: ArtBody; badge: string }) {
  if (body === 'disc') return <Roundel icon={icon} />;
  if (icon === 'checker' || icon === 'checker_king' || body === 'none') {
    return <Disc crowned={icon === 'checker_king'} />;
  }
  const shape = BODIES[body];
  return (
    <>
      {shape.parts}
      <g transform={shape.head}>{HEADS[icon] ?? HEADS.gem}</g>
      {badge && (
        <text className="badge" x="50" y={body === 'small' ? 75 : 73.5} textAnchor="middle">
          {badge}
        </text>
      )}
    </>
  );
}
