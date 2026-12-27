import { useEffect } from 'react';
import { PageHeader } from '@/components/PageHeader';
import { WindowsEditor } from '@/features/windows/WindowsEditor';
import {
  ProfileSelect,
  useSelectedProfile,
} from '@/features/profiles/ProfileSelect';
import { useProfileStore } from '@/stores/profileStore';

export function WindowsPage() {
  const { data, problems, load } = useProfileStore();

  useEffect(() => {
    void load();
  }, [load]);

  const profile = useSelectedProfile(data);

  return (
    <>
      <PageHeader
        title="Windows"
        description="Wallpaper, lock screen and Windows colors that change with the profile."
      />
      {problems.length > 0 && (
        <ul
          role="alert"
          className="mb-6 rounded-xl border border-destructive/50 px-4 py-3 text-sm"
        >
          {problems.map((problem) => (
            <li key={problem}>{problem}</li>
          ))}
        </ul>
      )}
      {data && profile && (
        <>
          <ProfileSelect data={data} selected={profile.id} />
          <WindowsEditor
            key={profile.id}
            id={profile.id}
            active={profile.id === data.active}
          />
        </>
      )}
      {data && !profile && (
        <p className="text-sm text-muted-foreground">
          Create a profile first. It stores the look of Windows.
        </p>
      )}
    </>
  );
}
