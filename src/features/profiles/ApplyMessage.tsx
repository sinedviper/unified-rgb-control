import { Button } from '@/components/ui/button';
import { Message } from '@/components/ui/message';
import { themeRig } from '@/features/lamps/rig';
import type { Profile } from '@/services/backend';
import { useDeviceStore } from '@/stores/deviceStore';
import { useProfileStore } from '@/stores/profileStore';

/** Tells on every page how a theme is getting on, and what it left out. */
export function ApplyMessage() {
  const { data, applying, partial, applyNow, closePartial } = useProfileStore();
  const nameOf = (id: number) =>
    data?.profiles.find((p) => p.id === id)?.name ?? 'The theme';

  if (applying) {
    return (
      <Message
        kind="busy"
        title={`Applying ${nameOf(applying.id)}`}
        className="toast"
      >
        <Progress lights={applying.lights} />
      </Message>
    );
  }
  const theme = data?.profiles.find((p) => p.id === partial?.id);
  if (!partial || !theme) return null;
  return (
    <Message
      kind="warn"
      title={<Title theme={theme} />}
      className="toast"
      action={
        <Button
          size="sm"
          variant="outline"
          onClick={() => void applyNow(theme.id)}
        >
          Try again
        </Button>
      }
      onClose={closePartial}
    >
      {partial.problems.map((problem) => (
        <p key={problem}>{problem}</p>
      ))}
    </Message>
  );
}

function Progress({ lights }: { lights: number }) {
  const waiting = useDeviceStore(
    ({ lampStates }) =>
      Object.values(lampStates).filter((state) => state === 'waiting').length,
  );
  return waiting > 0
    ? `${lights - waiting} of ${lights} lights have answered`
    : 'The lights are done. Now the display, Windows and the fans.';
}

/** Names the device if it is only one. */
function Title({ theme }: { theme: Profile }) {
  const { devices, lampStates } = useDeviceStore();
  const silent = themeRig(theme.lights, devices).filter(
    ({ missing, lamps }) =>
      missing || lamps.some(({ key }) => lampStates[key] === 'gone'),
  );
  const what =
    silent.length === 1
      ? `${silent[0].name} did not answer`
      : 'not everything worked';
  return `${theme.name} is on, but ${what}`;
}
