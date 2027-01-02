import type { ReactNode } from 'react';
import { strings } from '../shared/i18n/strings';
import { GROUP_PAGES, NAV_ICONS, type Nav, RAIL, groupOf, isGroup } from './navigation';

/** What goes on in ranked games, told on the way there. */
export interface LadderNews {
  challenges: number;
  searching: boolean;
}

interface RailProps {
  /** The page that is open; `board` while it is the game itself. */
  here: Nav | 'board';
  /** The game or the room to go back to, when there is one. */
  table: 'board' | 'room' | null;
  news: LadderNews;
  onOpen: (nav: Nav) => void;
  onBoard: () => void;
  /** What stands below the pages. */
  children: ReactNode;
}

/** The pages of the app beside every page (roadmap 62): those of a group show while it is open. On a phone
 * it is the bar at the bottom, without them. */
export function Rail({ here, table, news, onOpen, onBoard, children }: RailProps) {
  const open = here === 'board' ? null : groupOf(here);
  const item = (id: Nav | 'board', label: string, onClick: () => void, className = '') => (
    <button
      key={id}
      type="button"
      className={`nav-item${className}${here === id ? ' active' : ''}`}
      data-nav={id}
      title={label}
      aria-current={here === id ? 'page' : undefined}
      onClick={onClick}
    >
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d={NAV_ICONS[id]} />
      </svg>
      <span>{label}</span>
      {(id === 'games' || id === 'ladder') && <LadderMark news={news} />}
    </button>
  );
  const page = (id: Nav, className?: string) => item(id, strings.navNames[id], () => onOpen(id), className);
  return (
    <nav className="rail" aria-label={strings.appTitle}>
      <div className="logo">
        <svg viewBox="0 0 100 100" aria-hidden="true">
          <path d="M30 78C30 66 36 58 44 52C40 52 34 54 30 58C26 61 21 60 19 56C17 52 17 48 21 44C27 36 32 28 36 22L34 11L42 17C46 15 50 14 54 15C68 18 76 32 76 50C76 62 74 70 72 78Z" />
          <rect x="22" y="77" width="56" height="11" rx="5" />
        </svg>
        <span className="logo-text">{strings.appTitle}</span>
      </div>
      {RAIL.flatMap((id) => [
        page(id, open === id ? ' open' : ''),
        ...(id === 'home' && table ? [item('board', strings.navNames[table], onBoard)] : []),
        ...(isGroup(id) && open === id ? GROUP_PAGES[id].map((inner) => page(inner, ' nav-sub')) : []),
      ])}
      {children}
    </nav>
  );
}

function LadderMark({ news }: { news: LadderNews }) {
  if (news.challenges > 0) {
    return (
      <span className="rail-count" data-challenges={news.challenges} title={strings.duelTitle}>
        {news.challenges}
      </span>
    );
  }
  return news.searching ? (
    <span className="searching-dot" data-searching="" aria-label={strings.ladderSearching} role="img" />
  ) : null;
}
