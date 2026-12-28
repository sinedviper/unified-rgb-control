import { closeNews } from '@/services/backend';
import { useProfileStore } from '@/stores/profileStore';
import { newerThan, RELEASES } from './releases';
import { UpdateMessage } from './UpdateMessage';
import { useUpdate } from './useUpdate';
import { WhatsNew } from './WhatsNew';

/** On every page: a new version, and what is new after an update. */
export function Updates() {
  const { view, news } = useUpdate();
  // Both messages would be in the same corner.
  const isTaken = useProfileStore(
    ({ applying, partial }) => applying !== null || partial !== null,
  );
  if (!view) return null;
  if (view.updatedFrom) {
    return (
      <WhatsNew
        releases={newerThan(RELEASES, view.updatedFrom)}
        onClose={() => void closeNews()}
      />
    );
  }
  if (isTaken) return null;
  return <UpdateMessage view={view} news={news} className="toast" />;
}
