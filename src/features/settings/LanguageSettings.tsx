import { useEffect, useState } from 'react';
import { Problems } from '@/components/ui/message';
import { Select } from '@/components/ui/select';
import { t } from '@/i18n';
import {
  getLanguage,
  setLanguage,
  type LanguageChoice,
} from '@/services/backend';

/** Every language is called what its speakers call it. */
const LANGUAGES = [
  { value: 'en', label: 'English' },
  { value: 'uk', label: 'Українська' },
  { value: 'ru', label: 'Русский' },
];

/** A row of a card. */
export function LanguageSettings() {
  const [choice, setChoice] = useState<LanguageChoice | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let ignore = false;
    getLanguage().then(
      (loaded) => !ignore && setChoice(loaded.choice),
      (reason: unknown) => !ignore && setError(String(reason)),
    );
    return () => {
      ignore = true;
    };
  }, []);

  async function change(next: LanguageChoice) {
    setError(null);
    try {
      await setLanguage(next);
      setChoice(next);
    } catch (reason) {
      setError(String(reason));
    }
  }

  return (
    <div className="row flex-wrap">
      <div className="min-w-0 flex-1">
        <p className="lab">{t('Language')}</p>
        <p className="small muted">
          {t(
            'Changes at once. The names of your themes and files stay as they are.',
          )}
        </p>
      </div>
      <Select
        label={t('Language')}
        className="w-57.5"
        value={choice ?? 'auto'}
        disabled={choice === null}
        options={[{ value: 'auto', label: t('Same as Windows') }, ...LANGUAGES]}
        onChange={(next) => void change(next as LanguageChoice)}
      />
      {error && <Problems problems={[error]} />}
    </div>
  );
}
