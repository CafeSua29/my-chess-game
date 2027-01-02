import { type KeyboardEvent, useEffect, useRef, useState } from 'react';
import type { WindowMode } from '../../../../shared/window';
import { useQuits, useWholeScreen, useWindowState, windowCommand } from './appWindow';
import { strings } from '../../shared/i18n/strings';

/** The modes of the window side by side, as this system has them. */
export function WindowModes({ mode, onMode }: { mode: WindowMode; onMode: (mode: WindowMode) => void }) {
  const state = useWindowState();
  const modes = state?.modes ?? ['windowed', 'fullscreen'];
  // Where there is no borderless mode the full screen stands in for it.
  const active = modes.includes(mode) ? mode : 'fullscreen';
  return (
    <div
      className={`segmented window-modes${modes.length === 3 ? ' three' : ''}`}
      role="radiogroup"
      aria-label={strings.settingWindowMode}
    >
      {modes.map((id) => (
        <button
          key={id}
          type="button"
          role="radio"
          aria-checked={active === id}
          className={active === id ? 'active' : ''}
          data-window-mode={id}
          onClick={() => onMode(id)}
        >
          {strings.windowModes[id]}
        </button>
      ))}
    </div>
  );
}

/** The page under a dialog does not hear its keys; the App does hear Esc and those of the window. */
function keepKeys(event: KeyboardEvent): void {
  if (event.key !== 'Escape' && event.key !== 'F11' && !event.ctrlKey && !event.altKey) event.stopPropagation();
}

interface GameMenuProps {
  mode: WindowMode;
  onMode: (mode: WindowMode) => void;
  /** What becomes of the game while the menu is open; null without one. */
  note: string | null;
  /** Saves the game and tells its name, or null when that failed; absent when there is none to save. */
  onSave?: () => Promise<string | null>;
  onContinue: () => void;
  onSettings: () => void;
  onHome: () => void;
  onQuit: () => void;
}

/** The menu of the Esc key, over any page (roadmap 53). */
export function GameMenu({ mode, onMode, note, onSave, onContinue, onSettings, onHome, onQuit }: GameMenuProps) {
  const [saved, setSaved] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const wholeScreen = useWholeScreen();
  const quits = useQuits();
  const save = async (): Promise<void> => {
    if (!onSave) return;
    setSaving(true);
    setSaved(await onSave());
    setSaving(false);
  };
  return (
    <div
      className="modal-backdrop"
      onKeyDown={keepKeys}
      onPointerDown={(event) => {
        if (event.target === event.currentTarget) onContinue();
      }}
    >
      <div className="modal game-menu" role="dialog" aria-modal="true" aria-label={strings.gameMenuTitle}>
        <h2>{strings.gameMenuTitle}</h2>
        {note && <p className="hint">{note}</p>}
        <button type="button" className="primary big menu-go-on" autoFocus onClick={onContinue}>
          {strings.gameMenuContinue}
        </button>
        {onSave && (
          <button type="button" className="menu-save" disabled={saving || saved !== null} onClick={() => void save()}>
            {saved === null ? strings.gameMenuSave : strings.gameMenuSaved(saved)}
          </button>
        )}
        <button type="button" className="menu-settings" onClick={onSettings}>
          {strings.gameMenuSettings}
        </button>
        <button type="button" className="menu-home" onClick={onHome}>
          {strings.gameMenuHome}
        </button>
        {!wholeScreen && (
          <div className="menu-window">
            <WindowModes mode={mode} onMode={onMode} />
            <button
              type="button"
              className="link menu-minimize"
              onClick={() => void windowCommand({ type: 'minimize' })}
            >
              {strings.gameMenuMinimize}
            </button>
          </div>
        )}
        {quits && (
          <button type="button" className="menu-leave" onClick={onQuit}>
            {strings.gameMenuQuit}
          </button>
        )}
      </div>
    </div>
  );
}

/** Asked when quitting would lose a game with other people. */
export function QuitDialog({ why, onStay, onQuit }: { why: string; onStay: () => void; onQuit: () => void }) {
  const [leaving, setLeaving] = useState(false);
  const stay = useRef<HTMLButtonElement>(null);
  useEffect(() => stay.current?.focus(), []);
  return (
    <div className="modal-backdrop" onKeyDown={keepKeys}>
      <div className="modal quit-dialog" role="alertdialog" aria-modal="true" aria-label={strings.quitTitle}>
        <h2>{strings.quitTitle}</h2>
        <p>{why}</p>
        <div className="quit-actions">
          <button type="button" className="primary quit-stay" ref={stay} disabled={leaving} onClick={onStay}>
            {strings.quitStay}
          </button>
          <button
            type="button"
            className="danger quit-anyway"
            disabled={leaving}
            onClick={() => {
              setLeaving(true);
              onQuit();
            }}
          >
            {leaving ? strings.quitLeaving : strings.quitAnyway}
          </button>
        </div>
      </div>
    </div>
  );
}
