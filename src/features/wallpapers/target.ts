import type { WindowsScreen } from '@/services/backend';

/** The profile that wallpapers are set for. */
export interface Target {
  /** Null without any profile. */
  id: number | null;
  busy: boolean;
  /** Runs a change. `done` names the changed screen, if any. */
  run: (
    action: () => Promise<string[] | void>,
    done: WindowsScreen | 'moving' | null,
  ) => Promise<boolean>;
}
