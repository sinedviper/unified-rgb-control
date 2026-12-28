import changelog from '@/changelog.json';

/** A version and what is new in it. */
export interface Release {
  version: string;
  date: string;
  changes: { en: string[]; uk?: string[]; ru?: string[] };
}

export const RELEASES: Release[] = changelog;

function compare(a: string, b: string) {
  const [left, right] = [a, b].map((v) => v.split('.').map(Number));
  return left[0] - right[0] || left[1] - right[1] || left[2] - right[2];
}

export function newerThan(releases: Release[], version: string) {
  return releases.filter((release) => compare(release.version, version) > 0);
}

/** A release on GitHub carries the changelog, because this app is older. */
export function readNotes(notes: string | null): Release[] {
  try {
    return JSON.parse(notes ?? '[]') as Release[];
  } catch {
    return [];
  }
}
