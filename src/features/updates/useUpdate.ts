import { useEffect, useState } from 'react';
import {
  getAppVersion,
  getUpdate,
  onUpdateChange,
  type UpdateView,
} from '@/services/backend';
import { newerThan, readNotes, type Release } from './releases';

/** Follows the search for a new version and its installation. */
export function useUpdate() {
  const [view, setView] = useState<UpdateView | null>(null);
  const [current, setCurrent] = useState<string | null>(null);

  useEffect(() => {
    let ignore = false;
    const failed = (reason: unknown) => console.error(reason);
    const load = () =>
      getUpdate().then((next) => !ignore && setView(next), failed);
    const listening = onUpdateChange(() => void load());
    // After that, so that no change is missed.
    listening.then(load).catch(failed);
    getAppVersion().then((next) => !ignore && setCurrent(next), failed);
    return () => {
      ignore = true;
      listening.then((stop) => stop()).catch(() => undefined);
    };
  }, []);

  const news: Release[] =
    view && current ? newerThan(readNotes(view.notes), current) : [];
  return { view, current, news };
}
