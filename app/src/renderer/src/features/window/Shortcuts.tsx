import { strings } from '../../shared/i18n/strings';

/** The keys of the game, a row each. */
export function ShortcutList() {
  return (
    <dl className="shortcuts">
      {strings.shortcuts.map(([keys, what]) => (
        <div key={what} className="shortcut">
          <dt>
            {keys.map((key) => (
              <kbd key={key}>{key}</kbd>
            ))}
          </dt>
          <dd>{what}</dd>
        </div>
      ))}
    </dl>
  );
}

/** The same over any page, opened with the ? key (roadmap 65). `App` closes it on Esc. */
export function ShortcutsDialog({ onClose }: { onClose: () => void }) {
  return (
    <div
      className="modal-backdrop"
      onPointerDown={(event) => {
        if (event.target === event.currentTarget) onClose();
      }}
    >
      <div className="modal shortcuts-dialog" role="dialog" aria-modal="true" aria-label={strings.shortcutsTitle}>
        <h2>{strings.shortcutsTitle}</h2>
        <ShortcutList />
        <button type="button" className="primary shortcuts-close" autoFocus onClick={onClose}>
          {strings.closeDialog}
        </button>
      </div>
    </div>
  );
}
