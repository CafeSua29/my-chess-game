import { strings } from '../shared/i18n/strings';

/** A page of the app. */
export type Page =
  | 'play'
  | 'online'
  | 'ladder'
  | 'saves'
  | 'quest'
  | 'lessons'
  | 'puzzles'
  | 'practice'
  | 'study'
  | 'library'
  | 'guide'
  | 'stats'
  | 'settings';

/** Pages that do the same kind of thing stand behind one button, which opens a page to choose from. */
export type Group = 'games' | 'learn';

export type Nav = 'home' | Group | Page;

/** What can have a card of its own; the rest is only in the rail. */
export type CardNav = Exclude<Nav, 'home' | 'stats' | 'settings'>;

export const GROUP_PAGES: Record<Group, readonly Exclude<CardNav, Group>[]> = {
  games: ['play', 'online', 'ladder', 'saves'],
  learn: ['lessons', 'puzzles', 'practice', 'study', 'library', 'guide'],
};

/** The rail from top to bottom. It has to fit across a phone, so a new page goes into a group. */
export const RAIL: readonly Nav[] = ['home', 'games', 'quest', 'learn', 'stats', 'settings'];

/** The pages that can stand beside a board; the others take the whole width. */
const BESIDE_BOARD: readonly Nav[] = ['play', 'online', 'saves', 'settings'];

export function isGroup(nav: Nav): nav is Group {
  return nav in GROUP_PAGES;
}

/** The group a page belongs to; a group belongs to itself. */
export function groupOf(nav: Nav): Group | null {
  if (isGroup(nav)) return nav;
  const groups = Object.keys(GROUP_PAGES) as Group[];
  return groups.find((group) => GROUP_PAGES[group].some((page) => page === nav)) ?? null;
}

export function standsBesideBoard(nav: Nav): boolean {
  return BESIDE_BOARD.includes(nav);
}

/** What the card of a page or a group says under its name: of a group, what is in it. */
export function navHint(nav: CardNav): string {
  return isGroup(nav) ? GROUP_PAGES[nav].map((page) => strings.navNames[page]).join(' · ') : strings.navHints[nav];
}

/** 24×24 strokes. `board` is the game that is going on, `resume` the one the app was closed in. */
export const NAV_ICONS: Record<Nav | 'board' | 'resume', string> = {
  home: 'M4 11l8-7l8 7M6 9.5V20h4.5v-6h3v6H18V9.5',
  board: 'M4 4h16v16H4zM12 4v16M4 12h16',
  resume: 'M7 4l12 8l-12 8z',
  games:
    'M12 3a3.5 3.5 0 1 0 0 7a3.5 3.5 0 1 0 0-7M8.5 10.5h7M10 10.5c0 3.5-.8 5.5-2.5 7.5h9c-1.7-2-2.5-4-2.5-7.5M6 21h12',
  play: 'M5 8h14v11H5zM12 8V4M9 12.5v1M15 12.5v1M9.5 16.5h5M2 12v3M22 12v3',
  online:
    'M9 5a3 3 0 1 0 0 6a3 3 0 1 0 0-6M3 20c0-4 2.5-6 6-6s6 2 6 6M16 5.5a3 3 0 0 1 0 5.5M17.5 14.5c2.3 .7 3.5 2.6 3.5 5.5',
  ladder: 'M5 21h14M9 21v-6h6v6M7 4h10v5a5 5 0 0 1-10 0zM7 6H4v1a3 3 0 0 0 3 3M17 6h3v1a3 3 0 0 1-3 3',
  saves: 'M5 3h11l3 3v15H5zM8 3v6h7V3M8 21v-7h8v7',
  quest: 'M5 21V4M5 5h12l-3 4l3 4H5M9 21H3',
  learn: 'M3 9l9-4l9 4l-9 4zM7 11v5c3 2.5 7 2.5 10 0v-5M21 9v6',
  lessons: 'M6 3h8l4 4v14H6zM14 3v4h4M9 12h6M9 16h6',
  puzzles: 'M4 8h4a2.5 2.5 0 1 1 5 0h4v4a2.5 2.5 0 1 1 0 5v3H4z',
  practice: 'M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18M12 8a4 4 0 1 0 0 8a4 4 0 1 0 0-8M12 12h.01',
  study: 'M5 4h11a3 3 0 0 1 3 3v13H8a3 3 0 0 1-3-3zM5 17a3 3 0 0 1 3-3h11M9 8h6',
  library: 'M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z',
  guide: 'M3 5c3-1.5 6-1.5 9 1c3-2.5 6-2.5 9-1v14c-3-1-6-1-9 1c-3-2-6-2-9-1zM12 6v14',
  stats: 'M4 20h16M6 20v-7h3v7M11 20V5h3v15M16 20v-11h3v11',
  settings:
    'M12 9a3 3 0 1 0 0 6a3 3 0 1 0 0-6M12 2v3M12 19v3M2 12h3M19 12h3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M4.9 19.1L7 17M17 7l2.1-2.1',
};
