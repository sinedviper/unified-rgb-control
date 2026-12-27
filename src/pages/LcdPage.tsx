import { useEffect } from 'react';
import { PageHeader } from '@/components/PageHeader';
import { DisplayEditor } from '@/features/display/DisplayEditor';
import {
  ProfileSelect,
  useSelectedProfile,
} from '@/features/profiles/ProfileSelect';
import { useDeviceStore } from '@/stores/deviceStore';
import { useProfileStore } from '@/stores/profileStore';

export function LcdPage() {
  const lcd = useDeviceStore((state) =>
    state.integrations.find((i) => i.id === 'ocypus-lcd'),
  );
  const { data, problems, load } = useProfileStore();

  useEffect(() => {
    void load();
  }, [load]);

  const profile = useSelectedProfile(data);
  const messages = lcd?.message ? [...problems, lcd.message] : problems;

  return (
    <>
      <PageHeader
        title="LCD Display"
        description="Put text and system readings over a picture. Every profile has its own display."
      />

      {messages.length > 0 && (
        <ul
          role="alert"
          className="mb-6 rounded-xl border border-destructive/50 px-4 py-3 text-sm"
        >
          {messages.map((message) => (
            <li key={message}>{message}</li>
          ))}
        </ul>
      )}

      {data && profile && (
        <>
          <ProfileSelect data={data} selected={profile.id} />
          <DisplayEditor
            key={profile.id}
            profile={profile}
            active={profile.id === data.active}
            display={data.display}
          />
        </>
      )}
      {data && !profile && (
        <p className="text-sm text-muted-foreground">
          Create a profile first. It stores what the display shows.
        </p>
      )}
    </>
  );
}
