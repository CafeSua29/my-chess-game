// The small pictures of a run (roadmap 51): relics, potions, gear, events, enemies, arenas and the
// steps of the way, and those of the races and classes (roadmap 52). `data/quest/*.toml` and
// `data/traits/*.toml` name them by key; `quest.test.ts` checks that every key of the data is drawn
// here.

/** 24 × 24, drawn as strokes like the icons of the menu. */
export const QUEST_ICONS: Readonly<Record<string, string>> = {
  anvil: 'M3 7h13c0 3 2 4 5 4c-1 2-4 3-7 3v3h3v3H7v-3h3v-3C7 14 5 12 5 10H3z',
  ambush: 'M3 10c3 5 15 5 18 0M6 13l-2 3M10 15l-1 3M14 15l1 3M18 13l2 3',
  axe: 'M6 21L16 7M13 4c3-1 6 0 8 3c-2 3-5 4-8 3zM14 9l-3-3',
  banner: 'M6 3v18M6 4h12l-3 4l3 4H6',
  belt: 'M2 9h20v6H2zM9 8h6v8H9zM12 12h3',
  bird: 'M3 12c3-1 5-4 9-4c2-3 6-3 7 0l3 1l-3 2c0 5-4 8-9 8l-4 2l1-4c-2-1-3-2-4-5zM17 8.5v.01M8 13c2 1.5 4 1.5 6-1',
  bolt: 'M13 2L5 14h6l-1 8l8-12h-6z',
  bomb: 'M10 8a6.5 6.5 0 1 0 0 13a6.5 6.5 0 1 0 0-13M14 9l3-3M17 6c1-2 3-2 4-1M19 3v.01',
  book: 'M5 4h11a3 3 0 0 1 3 3v13H8a3 3 0 0 1-3-3zM5 17a3 3 0 0 1 3-3h11M9 8h6',
  boots: 'M8 3v11l-3 3v3h14v-2c0-2-3-3-6-4V3zM5 17h14',
  bow: 'M6 3c10 1 14 6 15 15M6 3l15 15M4 20L16 8M16 8h-4M16 8v4M4 20v-3M4 20h3',
  bread: 'M4 11a4 4 0 0 1 4-5h8a4 4 0 0 1 4 5l-1 1v6H5v-6zM9 6v3M13 6v3',
  bull: 'M3 4c0 5 3 6 5 6M21 4c0 5-3 6-5 6M8 9c2-1 6-1 8 0c1 4 0 8-2 11h-4c-2-3-3-7-2-11zM10 13h.01M14 13h.01M10.5 17h3',
  calendar: 'M4 6h16v15H4zM4 10h16M8 3v5M16 3v5M8 14h3v3H8z',
  burst: 'M12 2l2 6l5-3l-3 5l6 2l-6 2l3 5l-5-3l-2 6l-2-6l-5 3l3-5l-6-2l6-2l-3-5l5 3z',
  camp: 'M12 4L3 20h18zM12 12l-3 8h6z',
  cannon: 'M4 17a3 3 0 1 0 6 0a3 3 0 1 0-6 0M8 14l11-6l2 3l-11 5M3 21h18',
  cards: 'M4 7l9-3l4 13l-9 3zM14 6l5 1l-2 12l-3-.5',
  castle: 'M3 21V9h4V6h2v3h6V6h2v3h4v12zM10 21v-5a2 2 0 0 1 4 0v5M3 13h18',
  chest: 'M3 10a4 4 0 0 1 4-4h10a4 4 0 0 1 4 4v9H3zM3 12h18M12 10v4',
  cloak: 'M9 3h6l5 18H4zM9 3c0 3 6 3 6 0M12 6v15',
  coin: 'M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18M12 7v10M14.5 9.5c-1-1.5-5-1.5-5 .5c0 2.5 5 1.5 5 4c0 2-4 2-5 .5',
  cross: 'M9 3h6v6h6v6h-6v6H9v-6H3V9h6z',
  crown: 'M4 18h16l1-10l-5 4l-4-7l-4 7l-5-4zM4 21h16',
  crystal: 'M12 2l6 7l-6 13l-6-13zM6 9h12M12 2l-2 7l2 13M12 2l2 7',
  dagger: 'M12 2l3 5v8H9V7zM12 5v10M6 15h12M12 15v5M10 21h4',
  die: 'M5 4h14a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1zM8.5 8.5h.01M15.5 8.5h.01M12 12h.01M8.5 15.5h.01M15.5 15.5h.01',
  dragon: 'M4 18c4 1 6-2 5-5c-1-3 1-6 5-6l-1-3l4 2l3 4l-3 1l-2-1c0 2 2 3 1 6c-1 4-6 6-12 2z',
  event: 'M9 9a3 3 0 1 1 4 3c-1 .7-1 1.5-1 2.5M12 18h.01M12 2a10 10 0 1 0 0 20a10 10 0 1 0 0-20',
  eye: 'M2 12c4-7 16-7 20 0c-4 7-16 7-20 0zM12 9a3 3 0 1 0 0 6a3 3 0 1 0 0-6',
  feather: 'M20 4c-8 0-13 5-13 12v1M7 17l-3 3M7 17c7 0 12-4 13-13M10 14l5-5',
  field: 'M3 6h18v12H3zM3 12h18M9 6v12M15 6v12',
  fist: 'M6 12V8.5a1.7 1.7 0 0 1 3.4 0V11M9.4 8a1.7 1.7 0 0 1 3.4 0v3M12.8 8a1.7 1.7 0 0 1 3.4 0v3M16.2 9a1.6 1.6 0 0 1 3 0v5c0 3-1 5-3 6.5V21H9v-2c-3-1-4-3-4-5a2 2 0 0 1 2-2h5',
  flag: 'M6 21V4M6 4c4-2 6 2 12 0v9c-6 2-8-2-12 0',
  flask: 'M10 3h4M10.5 3v6L5 19a1.5 1.5 0 0 0 1.5 2h11a1.5 1.5 0 0 0 1.5-2l-5.5-10V3M7.5 15h9',
  fog: 'M4 8h11a3 3 0 1 0-3-3M3 12h17M5 16h13a2.5 2.5 0 1 1-2.5 2.5',
  forest: 'M8 3l5 8h-3l4 6H2l4-6H3zM8 17v4M17 8l4 7h-3M17 15v6',
  gate: 'M4 21V10a8 8 0 0 1 16 0v11M4 21h16M9 21V9M15 21V9M12 21V7M4 14h16',
  gear: 'M12 8.5a3.5 3.5 0 1 0 0 7a3.5 3.5 0 1 0 0-7M12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.2 2.2M16.2 16.2l2.2 2.2M5.6 18.4l2.2-2.2M16.2 7.8l2.2-2.2M12 6a6 6 0 1 0 0 12a6 6 0 1 0 0-12',
  heart: 'M12 20C5 15 3 11 3 8a4.5 4.5 0 0 1 9-1a4.5 4.5 0 0 1 9 1c0 3-2 7-9 12z',
  horn: 'M3 10v4l12 4V6zM15 6c4 1 6 3 6 6s-2 5-6 6M6 15l1 5h3l-1-4',
  horse: 'M8 21c0-5 3-6 3-9l-4 2l-2-3l5-5l1-3l3 2c5 1 7 6 6 16zM12 8.5v.01M14 6c2 3 3 6 3 10',
  hourglass: 'M6 3h12M6 21h12M7 3c0 5 5 6 5 9s-5 4-5 9M17 3c0 5-5 6-5 9s5 4 5 9',
  infinity: 'M7 8c-5 0-5 8 0 8c4 0 6-8 10-8c5 0 5 8 0 8c-4 0-6-8-10-8z',
  jester: 'M5 13c0-4 3-7 7-7s7 3 7 7zM5 13l-2-5M19 13l2-5M12 6V3M3 8v.01M21 8v.01M12 3v.01M7 17h10M8 20h8',
  king: 'M12 2v6M9.5 4.5h5M8 21h8M7 21c-1-4-3-6-3-9a4 4 0 0 1 8-1a4 4 0 0 1 8 1c0 3-2 5-3 9',
  knight: 'M7 20h11c0-7-2-13-8-15l-1 3l-4 5l2 2l3-1c0 2-2 4-3 6z',
  lantern: 'M9 6h6l2 4v7l-2 3H9l-2-3v-7zM10 3h4v3h-4zM12 11v4',
  leaf: 'M7 18C5 9 11 4 20 4c1 9-4 16-13 14zM4 21C8 14 11 11 15 9M9 14l-1-4M12 11.5l4 .5',
  lock: 'M6 11h12v10H6zM8 11V8a4 4 0 0 1 8 0v3M12 15v3',
  mage: 'M12 3l5 12H7zM4 18c2.5-2 13.5-2 16 0c-2.5 2-13.5 2-16 0z',
  meteor: 'M9 12a5 5 0 1 0 5 5a5 5 0 0 0-5-5M13 13l8-9M9 12l6-8M17 15l4-3',
  mirror: 'M12 3a6 8 0 1 0 0 16a6 8 0 1 0 0-16M12 19v3M9 22h6M9.5 9l3-3M10 13l5-5',
  mud: 'M3 16c2-2 4-2 6 0s4 2 6 0s4-2 6 0M3 20c2-2 4-2 6 0s4 2 6 0s4-2 6 0M9 10v.01M15 7v.01',
  pagoda:
    'M12 2v2M5 8c4 0 6-2 7-4c1 2 3 4 7 4zM8 8v4M16 8v4M3 14c5 0 7-1 9-2c2 1 4 2 9 2zM7 14v7M17 14v7M4 21h16M10.5 21v-4h3v4',
  pawn: 'M12 4a3 3 0 1 0 0 6a3 3 0 1 0 0-6M9 10h6M10 10c0 4-2 6-3 9h10c-1-3-3-5-3-9M6 20h12',
  pit: 'M3 9c0-3 18-3 18 0s-18 3-18 0M5 10.5l3 9.5h8l3-9.5M10 13v4M14 13v4',
  portal: 'M12 3c-4 0-6 4-6 9s2 9 6 9s6-4 6-9s-2-9-6-9M12 7c-2 0-3 2-3 5s1 5 3 5s3-2 3-5s-1-5-3-5',
  puzzle: 'M4 8h4a2 2 0 1 1 4 0h4v4a2 2 0 1 1 0 4v4H4v-4a2 2 0 1 0 0-4z',
  rock: 'M4 18l3-8l5-4l5 3l3 9zM9 13l3-2l2 3',
  rook: 'M6 4v5h12V4M6 4h3v2h2V4h2v2h2V4h3M8 9l-1 9h10l-1-9M5 21h14v-3H5z',
  ruins: 'M4 21V7l3-2v4h3V4l3 2v15M17 21v-8l3 2v6M2 21h20',
  saddle: 'M3 9c3 3 6 3 8 1c1 3 5 4 10 2c-1 4-4 6-8 6c-5 0-9-3-10-9zM12 17v4M10 21h4',
  scroll:
    'M6 4h10a3 3 0 0 1 3 3v1h-5M6 4a2 2 0 0 0-2 2v11a3 3 0 0 0 3 3h9a3 3 0 0 0 3-3v-1H9v1a2 2 0 0 1-2 2M8 9h5M8 12h5',
  seal: 'M12 3a6 6 0 1 0 0 12a6 6 0 1 0 0-12M9 14l-2 7l5-3l5 3l-2-7M12 7v4M10 9h4',
  shield: 'M12 3l8 3v6c0 5-4 8-8 9c-4-1-8-4-8-9V6z',
  shop: 'M4 9l2-5h12l2 5M4 9v11h16V9M4 9a2.6 2.6 0 0 0 5.3 0a2.6 2.6 0 0 0 5.4 0a2.6 2.6 0 0 0 5.3 0M9 20v-5h6v5',
  shrine: 'M3 9l9-6l9 6M5 9v10M19 9v10M3 20h18M9 20v-6h6v6',
  skull: 'M12 3a8 8 0 0 0-5 14v3h10v-3a8 8 0 0 0-5-14zM9 12h.01M15 12h.01M11 20v-2M13 20v-2',
  spark: 'M12 3v5M12 16v5M3 12h5M16 12h5M6 6l3 3M15 15l3 3M18 6l-3 3M9 15l-3 3',
  spur: 'M3 7v3a5 5 0 0 0 9 3M12 13h3M18 10l1 2l2 1l-2 1l-1 2l-1-2l-2-1l2-1z',
  staff: 'M5 21L15 9M15 9a4 4 0 1 1 5-4a2 2 0 1 1-3 1M9 13l3 2.5M6 4v4M4 6h4M19 14v4M17 16h4',
  swap: 'M4 8h15M15 4l4 4l-4 4M20 16H5M9 12l-4 4l4 4',
  sword: 'M20 4l-10 10M20 4h-4L8 12l4 4l8-8zM6 14l4 4M4 20l4-4',
  target: 'M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18M12 7a5 5 0 1 0 0 10a5 5 0 1 0 0-10M12 12h.01',
  thorns: 'M4 20C8 14 14 12 20 4M8 15l-4-1M11 12l-1-4M15 9l-4-3M12 12l4 2M16 8l4 1',
  totem: 'M9 3h6v6H9zM7 9h10v6H7zM9 15h6v6H9zM11 6h.01M13 6h.01M10 12h4M5 11h2M17 11h2',
  tower: 'M8 21V8L7 7V3h2v2h2V3h2v2h2V3h2v4l-1 1v13zM6 21h12M11 21v-4h2v4M12 10v3',
  trap: 'M3 17h18M5 17l2-5l2 5l2-5l2 5l2-5l2 5',
  trophy: 'M7 4h10v5a5 5 0 0 1-10 0zM7 6H4c0 3 1 5 4 5M17 6h3c0 3-1 5-4 5M12 14v4M9 18h6M8 21h8',
  wave: 'M3 8c2-2 4-2 6 0s4 2 6 0s4-2 6 0M3 13c2-2 4-2 6 0s4 2 6 0s4-2 6 0M3 18c2-2 4-2 6 0s4 2 6 0s4-2 6 0',
  wind: 'M2 9h9a3 3 0 1 0-3-3M2 13h16a3 3 0 1 1-3 3M2 17h7',
  wings: 'M12 20V9M12 9C10 4 5 4 2 6c0 5 4 8 10 8M12 9c2-5 7-5 10-3c0 5-4 8-10 8',
  wisp: 'M12 2c1 4 6 6 6 12a6 6 0 0 1-12 0c0-3 2-4 2-7c2 1 3 2 3 4c1-2 2-5 1-9zM10 14h.01M14 14h.01M11 17.5h2',
};

/** What is drawn for a key the list does not know. */
const UNKNOWN = 'M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18M12 8v5M12 16h.01';

/** The picture of something of a run. */
export function QuestIcon({ icon, className = '' }: { icon: string; className?: string }) {
  return (
    <svg
      className={`quest-icon${className ? ` ${className}` : ''}`}
      viewBox="0 0 24 24"
      aria-hidden="true"
      data-quest-icon={icon}
    >
      <path d={QUEST_ICONS[icon] ?? UNKNOWN} />
    </svg>
  );
}
