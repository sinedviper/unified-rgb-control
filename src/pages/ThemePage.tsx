import {
  AppWindow,
  Fan,
  Monitor,
  Palette,
  type LucideIcon,
} from 'lucide-react';
import { useEffect } from 'react';
import { Navigate, NavLink, useNavigate, useParams } from 'react-router';
import { rich, t, type Text } from '@/i18n';
import { EmptyState } from '@/components/EmptyState';
import { ThemesError } from '@/components/LoadError';
import { BackButton } from '@/components/Page';
import { Button } from '@/components/ui/button';
import { CommitLine } from '@/components/ui/commit-line';
import { Problems } from '@/components/ui/message';
import { DisplayEditor } from '@/features/display/DisplayEditor';
import { ThemeFans } from '@/features/fans/ThemeFans';
import { useFans } from '@/features/fans/useFans';
import { Lighting } from '@/features/lighting/Lighting';
import { ThemeSelect } from '@/features/profiles/ThemeSelect';
import { WindowsEditor } from '@/features/windows/WindowsEditor';
import { useDeviceStore } from '@/stores/deviceStore';
import { useProfileStore } from '@/stores/profileStore';

const TABS: { tab: string; label: Text; icon: LucideIcon }[] = [
  { tab: 'lighting', label: 'Lighting', icon: Palette },
  { tab: 'display', label: 'Display', icon: Monitor },
  { tab: 'windows', label: 'Windows', icon: AppWindow },
  { tab: 'fans', label: 'Fans', icon: Fan },
];

/** The parts of one theme. */
export function ThemePage() {
  const { id, tab } = useParams();
  const navigate = useNavigate();
  const hasFans = useFans();
  const tabs = TABS.filter((part) => hasFans || part.tab !== 'fans');
  const { data, problems, busy, applying, load, apply } = useProfileStore();
  const displayProblem = useDeviceStore(
    (state) =>
      state.integrations.find((i) => i.id === 'ocypus-lcd')?.message ?? null,
  );

  useEffect(() => {
    void load();
  }, [load]);

  if (!data) {
    return (
      <div className="scroll">
        <ThemesError />
      </div>
    );
  }
  const theme = data.profiles.find((p) => p.id === Number(id));
  if (!theme) return <Navigate to="/themes" replace />;
  if (!tabs.some((part) => part.tab === tab)) {
    return <Navigate to={`/themes/${theme.id}/lighting`} replace />;
  }

  const active = theme.id === data.active;
  const shown =
    tab === 'display' && displayProblem
      ? [...problems, displayProblem]
      : problems;
  const applyButton = (label: string) => (
    <Button disabled={busy !== null} onClick={() => void apply(theme.id)}>
      {applying?.id === theme.id ? t('Applying') : label}
    </Button>
  );

  return (
    <>
      <header className="flex min-h-14 items-center gap-3 px-6 pt-3.5 pb-1.5">
        <BackButton to="/themes" label={t('Back to Themes')} />
        <ThemeSelect
          label={t('Theme to edit')}
          data={data}
          selected={theme.id}
          onChange={(next) => void navigate(`/themes/${next}/${tab}`)}
        />
        <span className="min-w-0 flex-1" />
        {tab !== 'lighting' && (
          <CommitLine mode={active ? 'live' : 'file'} name={theme.name} />
        )}
        {!active && tab !== 'lighting' && applyButton(t('Apply'))}
      </header>
      <nav aria-label={t('Parts of the theme')} className="tabs">
        {tabs.map(({ tab: value, label, icon: Icon }) => (
          <NavLink
            key={value}
            to={`/themes/${theme.id}/${value}`}
            replace
            draggable={false}
          >
            <Icon className="ic" aria-hidden />
            {t(label)}
          </NavLink>
        ))}
      </nav>
      <ThemesError className="mx-6 mt-4" />
      <Problems problems={shown} className="mx-6 mt-4" />
      {tab === 'lighting' &&
        (active ? (
          <Lighting />
        ) : (
          <EmptyState
            icon={Palette}
            title={t('Lights are edited live')}
            action={applyButton(
              t('Apply {name} and edit', { name: theme.name }),
            )}
          >
            {rich(
              'You see every change on your devices, so {name} has to be the active theme first.',
              { name: theme.name },
            )}
          </EmptyState>
        ))}
      {tab === 'display' && (
        <DisplayEditor
          key={theme.id}
          profile={theme}
          display={data.display}
          active={active}
        />
      )}
      {tab === 'windows' && (
        <div className="scroll">
          <WindowsEditor key={theme.id} id={theme.id} active={active} />
        </div>
      )}
      {tab === 'fans' && (
        <div className="scroll">
          <ThemeFans theme={theme} />
        </div>
      )}
    </>
  );
}
