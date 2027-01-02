import { useWindowState, windowCommand } from './appWindow';
import { strings } from '../../shared/i18n/strings';

const ICONS = {
  minimize: 'M3 8.5h10',
  maximize: 'M3.5 3.5h9v9h-9z',
  restore: 'M3.5 5.5h7v7h-7zM5.5 5.5v-2h7v7h-2',
  close: 'M3.5 3.5l9 9M12.5 3.5l-9 9',
} as const;

/** The title bar (roadmap 53): the window has none of the system on Windows, so that it can go without
 * one in the borderless mode. The bar is dragged and pressed twice as every other. */
export function WindowBar() {
  const state = useWindowState();
  if (!state?.ownBar || state.mode !== 'windowed') return null;
  const buttons: [keyof typeof ICONS, string, string, () => void][] = [
    ['minimize', 'minimize', strings.barMinimize, () => void windowCommand({ type: 'minimize' })],
    [
      state.maximized ? 'restore' : 'maximize',
      'maximize',
      state.maximized ? strings.barRestore : strings.barMaximize,
      () => void windowCommand({ type: 'maximize' }),
    ],
    // Main asks first when a game would be lost.
    ['close', 'close', strings.barClose, () => void windowCommand({ type: 'close' })],
  ];
  return (
    <header className="window-bar">
      <span className="window-bar-title">{strings.appTitle}</span>
      {buttons.map(([icon, id, label, onClick]) => (
        <button
          key={id}
          type="button"
          className={`window-bar-button bar-${id}`}
          tabIndex={-1}
          title={label}
          aria-label={label}
          onClick={onClick}
        >
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <path d={ICONS[icon]} />
          </svg>
        </button>
      ))}
    </header>
  );
}
