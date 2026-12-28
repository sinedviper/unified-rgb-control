import { Plus, SwatchBook } from 'lucide-react';
import { useEffect, useState } from 'react';
import { Link } from 'react-router';
import { t } from '@/i18n';
import { DevicesError, ThemesError } from '@/components/LoadError';
import { Button } from '@/components/ui/button';
import { Problems } from '@/components/ui/message';
import { SystemLoad } from '@/features/dashboard/SystemLoad';
import { ThemeHero } from '@/features/dashboard/ThemeHero';
import { ThemeSwitcher } from '@/features/dashboard/ThemeSwitcher';
import { NewTheme } from '@/features/profiles/ThemeDialogs';
import { useReadings } from '@/features/system/useReadings';
import { useProfileStore } from '@/stores/profileStore';

export function HomePage() {
  const readings = useReadings();
  const { data, problems, applying, busy, load } = useProfileStore();
  const [creating, setCreating] = useState(false);

  useEffect(() => {
    void load();
  }, [load]);

  const shown = applying?.id ?? data?.active ?? null;
  const theme = data?.profiles.find((p) => p.id === shown);

  return (
    <div className="scroll flex flex-col gap-4 *:flex-none">
      {creating && <NewTheme onClose={() => setCreating(false)} />}
      <ThemesError />
      <DevicesError />
      <Problems problems={problems} />
      {theme && (
        <ThemeHero
          theme={theme}
          display={data!.display}
          readings={readings}
          applying={applying !== null}
        />
      )}
      {data && !theme && (
        <section className="card">
          <div className="empty">
            <SwatchBook aria-hidden />
            {data.profiles.length === 0 ? (
              <>
                <h1 className="title">{t('No theme yet')}</h1>
                <p className="muted">
                  {t(
                    'Set the lights the way you like them, then keep them as a theme. You can add a display picture and a Windows look later.',
                  )}
                </p>
                <div className="flex flex-wrap justify-center gap-2">
                  <Button asChild variant="outline">
                    <Link to="/themes/lights">{t('Set lights')}</Link>
                  </Button>
                  <Button
                    disabled={busy !== null}
                    onClick={() => setCreating(true)}
                  >
                    <Plus />
                    {t('New theme from current lighting')}
                  </Button>
                </div>
              </>
            ) : (
              <>
                <h1 className="title">{t('No theme is on')}</h1>
                <p className="muted">
                  {t('Choose one below. Until then your PC keeps its look.')}
                </p>
              </>
            )}
          </div>
        </section>
      )}
      {data && data.profiles.length > 0 && (
        <ThemeSwitcher
          data={data}
          shown={shown}
          onNew={() => setCreating(true)}
        />
      )}
      <SystemLoad readings={readings} />
    </div>
  );
}
