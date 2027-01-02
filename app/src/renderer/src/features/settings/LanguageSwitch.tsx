import type { Language } from '../../shared/i18n/strings';
import { strings } from '../../shared/i18n/strings';

/** The languages side by side. */
export function LanguageSwitch({ value, onChange }: { value: Language; onChange: (language: Language) => void }) {
  return (
    <div className="lang-switch" role="radiogroup" aria-label={strings.languageLabel}>
      {(['vi', 'en'] as Language[]).map((language) => (
        <button
          key={language}
          type="button"
          role="radio"
          aria-checked={value === language}
          className={value === language ? 'active' : ''}
          data-lang={language}
          onClick={() => onChange(language)}
        >
          {language.toUpperCase()}
        </button>
      ))}
    </div>
  );
}
