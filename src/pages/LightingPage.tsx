import { useEffect } from 'react';
import { Navigate } from 'react-router';
import { t } from '@/i18n';
import { ThemesError } from '@/components/LoadError';
import { BackButton } from '@/components/Page';
import { Problems } from '@/components/ui/message';
import { Lighting } from '@/features/lighting/Lighting';
import { useProfileStore } from '@/stores/profileStore';

/** Lights without a theme, for example to create the first one from them. */
export function LightingPage() {
  const { data, problems, load } = useProfileStore();

  useEffect(() => {
    void load();
  }, [load]);

  if (data && data.active !== null) {
    return <Navigate to={`/themes/${data.active}/lighting`} replace />;
  }
  return (
    <>
      <header className="flex min-h-14 items-center gap-3 border-b px-6 py-2.5">
        <BackButton to="/themes" label={t('Back to Themes')} />
        <h1 className="title">{t('Lighting')}</h1>
      </header>
      <ThemesError className="mx-6 mt-4" />
      <Problems problems={problems} className="mx-6 mt-4" />
      {data && <Lighting />}
    </>
  );
}
