import { create } from 'zustand';
import { persist } from 'zustand/middleware';
import { parseHex } from '@/features/lighting/color';

export const MAX_COLORS = 40;

export const DEFAULT_COLORS = [
  '#ffffff',
  '#78d2ff',
  '#003cff',
  '#8c00ff',
  '#ff0000',
  '#ff5a00',
  '#00ff3c',
];

function validColors(colors: unknown): string[] | null {
  if (!Array.isArray(colors)) return null;
  return colors.filter(
    (c): c is string => typeof c === 'string' && parseHex(c) !== null,
  );
}

interface PaletteStore {
  /** Lowercase "#rrggbb", each at most once. */
  colors: string[];
  add: (color: string) => void;
  remove: (color: string) => void;
  reset: () => void;
  /** Leaves out what is not a color. */
  replace: (colors: unknown) => void;
}

/** The user's palette, kept in the web view's local storage. */
export const usePaletteStore = create<PaletteStore>()(
  persist(
    (set) => ({
      colors: DEFAULT_COLORS,
      add: (color) =>
        set(({ colors }) =>
          colors.includes(color) || colors.length >= MAX_COLORS
            ? {}
            : { colors: [...colors, color] },
        ),
      remove: (color) =>
        set(({ colors }) => ({ colors: colors.filter((c) => c !== color) })),
      reset: () => set({ colors: DEFAULT_COLORS }),
      replace: (colors) =>
        set((current) => ({ colors: validColors(colors) ?? current.colors })),
    }),
    {
      name: 'palette',
      partialize: ({ colors }) => ({ colors }),
      merge: (saved, current) => {
        const colors = (saved as { colors?: unknown } | undefined)?.colors;
        return { ...current, colors: validColors(colors) ?? current.colors };
      },
    },
  ),
);
