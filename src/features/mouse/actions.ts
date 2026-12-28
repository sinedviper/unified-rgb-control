import type { Text } from '@/i18n';
import type { MouseAction, Shortcut } from '@/services/backend';

/** What the buttons after left, right and middle do from the factory. */
export const FACTORY: Text[] = [
  'Back',
  'Forward',
  'Cycle DPI',
  'Back',
  'Forward',
];
/**
 * Where these buttons are, from the drawing in Logitech's quick start guide of the
 * PRO 2 LIGHTSPEED. Logitech calls the side buttons G4 to G7.
 */
export const PLACES: Text[] = [
  'Left side, back',
  'Left side, front',
  'Under the mouse',
  'Right side, back',
  'Right side, front',
];
export const MAX_LEVELS = 5;

const START_SHORTCUT: Shortcut = {
  ctrl: true,
  shift: false,
  alt: false,
  win: false,
  key: 'KeyC',
};

export const ACTION_GROUPS: {
  label: Text;
  actions: { label: Text; action: MouseAction }[];
}[] = [
  {
    label: 'Mouse',
    actions: [
      { label: 'Back', action: { type: 'click', button: 4 } },
      { label: 'Forward', action: { type: 'click', button: 5 } },
      { label: 'Middle click', action: { type: 'click', button: 3 } },
      { label: 'Left click', action: { type: 'click', button: 1 } },
      { label: 'Right click', action: { type: 'click', button: 2 } },
    ],
  },
  {
    label: 'DPI',
    actions: [
      { label: 'Cycle DPI', action: { type: 'cycleDpi' } },
      { label: 'Next DPI level', action: { type: 'nextDpi' } },
      { label: 'Previous DPI level', action: { type: 'previousDpi' } },
    ],
  },
  {
    label: 'Media',
    actions: [
      { label: 'Play or pause', action: { type: 'media', key: 'playPause' } },
      { label: 'Next track', action: { type: 'media', key: 'next' } },
      { label: 'Previous track', action: { type: 'media', key: 'previous' } },
      { label: 'Volume up', action: { type: 'media', key: 'volumeUp' } },
      { label: 'Volume down', action: { type: 'media', key: 'volumeDown' } },
      { label: 'Mute', action: { type: 'media', key: 'mute' } },
    ],
  },
  {
    label: 'Other',
    actions: [
      {
        label: 'Keyboard shortcut',
        action: { type: 'keys', shortcut: START_SHORTCUT },
      },
      { label: 'Off', action: { type: 'nothing' } },
    ],
  },
];

/** Identifies an option of the list. All shortcuts share one. */
export function actionId(action: MouseAction): string {
  if (action.type === 'click') return `click-${action.button}`;
  if (action.type === 'media') return `media-${action.key}`;
  return action.type;
}

export function findAction(id: string): MouseAction {
  if (id === 'cap') return { type: 'cap' };
  const options = ACTION_GROUPS.flatMap(({ actions }) => actions);
  const found = options.find(({ action }) => actionId(action) === id);
  return found?.action ?? { type: 'factory' };
}

/** 'KeyC' becomes 'C', 'ArrowUp' becomes 'Arrow Up'. */
export function keyName(code: string): string {
  return code
    .replace(/^(Key|Digit)(?=.$)/, '')
    .replace(/^Meta/, 'Win')
    .replace(/([a-z])([A-Z0-9])/g, '$1 $2');
}
