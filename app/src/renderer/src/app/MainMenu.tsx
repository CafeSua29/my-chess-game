import type { SaveInfo } from '../../../shared/protocol/index';
import { useQuits } from '../features/window/appWindow';
import { language, strings } from '../shared/i18n/strings';
import { GROUP_PAGES, type CardNav, type Group, NAV_ICONS, type Nav, navHint } from './navigation';

/** What there is to play and to learn; the rail beside it has the rest. */
const CARDS = ['games', 'quest', 'learn'] as const;

interface CardProps {
  id: string;
  icon: string;
  title: string;
  hint: string;
  lead?: boolean;
  onPick: () => void;
}

function MenuCard({ id, icon, title, hint, lead, onPick }: CardProps) {
  return (
    <button type="button" className={`menu-card${lead ? ' lead' : ''}`} data-menu={id} onClick={onPick}>
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d={icon} />
      </svg>
      <span className="menu-title">{title}</span>
      <span className="menu-hint">{hint}</span>
    </button>
  );
}

function NavCard({ nav, onOpen }: { nav: CardNav; onOpen: (nav: Nav) => void }) {
  return (
    <MenuCard
      id={nav}
      icon={NAV_ICONS[nav]}
      title={strings.navNames[nav]}
      hint={navHint(nav)}
      onPick={() => onOpen(nav)}
    />
  );
}

/** Who opens the game for the first time (roadmap 65): the level of the bot that suits them. Who has
 * never played goes to the lessons first. */
export const WELCOME_LEVELS = { new: { level: 1 }, some: { level: 2 }, good: { level: 4 } } as const;
type Welcome = keyof typeof WELCOME_LEVELS;
const WELCOMES = Object.keys(WELCOME_LEVELS) as Welcome[];

interface MainMenuProps {
  /** Answers the card for a first visit, or puts it away with null; null once that was done. */
  welcome: ((answer: Welcome | null) => void) | null;
  /** The variant of a game in progress, which can be taken up again. */
  gameName: string | null;
  /** The game the app was closed in (roadmap 45). */
  unfinished: SaveInfo | null;
  onContinue: () => void;
  onResume: (file: string) => void;
  onOpen: (nav: Nav) => void;
  onQuit: () => void;
}

/** The first screen: to go on with the game, and the few kinds of things there are to do (roadmap 62). */
export function MainMenu({ welcome, gameName, unfinished, onContinue, onResume, onOpen, onQuit }: MainMenuProps) {
  const quits = useQuits();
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
      {welcome && (
        <aside className="welcome-card" data-welcome="">
          <div>
            <h2>{strings.welcomeTitle}</h2>
            <p className="hint">{strings.welcomeHint}</p>
          </div>
          <div className="welcome-choices">
            {WELCOMES.map((answer) => (
              <button key={answer} type="button" data-welcome-answer={answer} onClick={() => welcome(answer)}>
                {strings.welcomeAnswers[answer]}
              </button>
            ))}
            <button type="button" className="ghost" data-welcome-answer="" onClick={() => welcome(null)}>
              {strings.welcomeSkip}
            </button>
          </div>
        </aside>
      )}
      <div className="menu-grid home-cards">
        {gameName !== null ? (
          <MenuCard
            lead
            id="continue"
            icon={NAV_ICONS.resume}
            title={strings.menuContinue}
            hint={strings.menuContinueHint(gameName)}
            onPick={onContinue}
          />
        ) : (
          unfinished && (
            <MenuCard
              lead
              id="resume"
              icon={NAV_ICONS.resume}
              title={strings.menuResume}
              hint={strings.menuResumeHint(
                language() === 'en' && unfinished.variant_name_en
                  ? unfinished.variant_name_en
                  : unfinished.variant_name,
                unfinished.ply,
              )}
              onPick={() => onResume(unfinished.file)}
            />
          )
        )}
        {CARDS.map((id) => (
          <NavCard key={id} nav={id} onOpen={onOpen} />
        ))}
      </div>
      {quits && (
        <footer className="menu-foot">
          <button type="button" className="quit-game" onClick={onQuit}>
            {strings.menuQuit}
          </button>
        </footer>
      )}
    </section>
  );
}

/** The page of a group: what its button in the menu stands for. */
export function GroupPage({ group, onOpen }: { group: Group; onOpen: (nav: Nav) => void }) {
  const pages = GROUP_PAGES[group];
  return (
    <section className="main-menu" data-group={group}>
      <h1 className="page-title">{strings.navNames[group]}</h1>
      <div className={`menu-grid${pages.length % 3 === 0 ? '' : ' pairs'}`}>
        {pages.map((id) => (
          <NavCard key={id} nav={id} onOpen={onOpen} />
        ))}
      </div>
    </section>
  );
}
