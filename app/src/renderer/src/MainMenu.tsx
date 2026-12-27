import type { SaveInfo } from '../../shared/protocol';
import { language, strings } from './strings';

/** What the main menu leads to (roadmap 18). */
export type MenuChoice = 'continue' | 'resume' | 'play' | 'online' | 'ladder' | 'lessons' | 'puzzles' | 'practice' | 'study' | 'stats' | 'import' | 'saves' | 'library' | 'guide' | 'settings';

/** Icons of the menu cards, 24×24 strokes; the rail shows some of them too. */
export const MENU_ICONS: Record<MenuChoice, string> = {
  continue: 'M7 4l12 8l-12 8z',
  resume: 'M7 4l12 8l-12 8z',
  play: 'M8 21h8M12 17v4M7 4h10l-1 9H8z',
  online: 'M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18M3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18',
  ladder: 'M5 21h14M9 21v-6h6v6M7 4h10v5a5 5 0 0 1-10 0zM7 6H4v1a3 3 0 0 0 3 3M17 6h3v1a3 3 0 0 1-3 3',
  lessons: 'M3 9l9-4l9 4l-9 4zM7 11v5c3 2.5 7 2.5 10 0v-5M21 9v6',
  puzzles: 'M4 8h4a2.5 2.5 0 1 1 5 0h4v4a2.5 2.5 0 1 1 0 5v3H4z',
  practice: 'M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18M12 8a4 4 0 1 0 0 8a4 4 0 1 0 0-8M12 12h.01',
  study: 'M5 4h11a3 3 0 0 1 3 3v13H8a3 3 0 0 1-3-3zM5 17a3 3 0 0 1 3-3h11M9 8h6',
  stats: 'M4 20h16M6 20v-7h3v7M11 20V5h3v15M16 20v-11h3v11',
  import: 'M12 3v12M7 10l5 5l5-5M4 17v3h16v-3',
  saves: 'M5 3h11l3 3v15H5zM8 3v6h7V3M8 21v-7h8v7',
  library: 'M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z',
  guide: 'M3 5c3-1.5 6-1.5 9 1c3-2.5 6-2.5 9-1v14c-3-1-6-1-9 1c-3-2-6-2-9-1zM12 6v14',
  settings:
    'M12 9a3 3 0 1 0 0 6a3 3 0 1 0 0-6M12 2v3M12 19v3M2 12h3M19 12h3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M4.9 19.1L7 17M17 7l2.1-2.1',
};

/**
 * The first screen: the choices of the game, as most games open, instead of an empty board.
 * `gameName` is the variant of a game in progress, which can be taken up again; `unfinished` the game
 * the app was closed in (roadmap 45).
 */
export function MainMenu({ gameName, unfinished, onPick }: {
  gameName: string | null;
  unfinished: SaveInfo | null;
  onPick: (choice: MenuChoice) => void;
}) {
  const items: [MenuChoice, string, string][] = [
    ...(gameName ? [['continue', strings.menuContinue, strings.menuContinueHint(gameName)] as [MenuChoice, string, string]] : []),
    ...(!gameName && unfinished
      ? [['resume', strings.menuResume, strings.menuResumeHint(language() === 'en' && unfinished.variant_name_en ? unfinished.variant_name_en : unfinished.variant_name, unfinished.ply)] as [MenuChoice, string, string]]
      : []),
    ['play', strings.menuPlay, strings.menuPlayHint],
    ['online', strings.menuOnline, strings.menuOnlineHint],
    ['ladder', strings.menuLadder, strings.menuLadderHint],
    ['lessons', strings.menuLessons, strings.menuLessonsHint],
    ['puzzles', strings.menuPuzzles, strings.menuPuzzlesHint],
    ['practice', strings.menuPractice, strings.menuPracticeHint],
    ['study', strings.menuStudy, strings.menuStudyHint],
    ['import', strings.menuImport, strings.menuImportHint],
    ['saves', strings.menuSaves, strings.menuSavesHint],
    ['stats', strings.menuStats, strings.menuStatsHint],
    ['library', strings.menuLibrary, strings.menuLibraryHint],
    ['guide', strings.menuGuide, strings.menuGuideHint],
    ['settings', strings.menuSettings, strings.menuSettingsHint],
  ];
  return (
    <section className="main-menu">
      <header className="menu-head">
        <svg className="menu-logo" viewBox="0 0 100 100" aria-hidden="true">
          <path d="M30 78C30 66 36 58 44 52C40 52 34 54 30 58C26 61 21 60 19 56C17 52 17 48 21 44C27 36 32 28 36 22L34 11L42 17C46 15 50 14 54 15C68 18 76 32 76 50C76 62 74 70 72 78Z" />
          <rect x="22" y="77" width="56" height="11" rx="5" />
        </svg>
        <div>
          <h1>{strings.appTitle}</h1>
          <p className="menu-tagline">{strings.menuTagline}</p>
        </div>
      </header>
      <div className="menu-grid">
        {items.map(([id, title, hint], index) => (
          <button key={id} type="button" className={`menu-card${index === 0 ? ' lead' : ''}`} data-menu={id} onClick={() => onPick(id)}>
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <path d={MENU_ICONS[id]} />
            </svg>
            <span className="menu-title">{title}</span>
            <span className="menu-hint">{hint}</span>
          </button>
        ))}
      </div>
    </section>
  );
}
