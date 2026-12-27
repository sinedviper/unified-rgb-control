import { useEffect, useRef, useState } from 'react';
import type { SearchPage } from '@/services/backend';

const DELAY_MS = 600;

interface Results<T> {
  items: T[];
  page: number;
  more: boolean;
  loading: boolean;
  error: string | null;
}

const START = { items: [], page: 0, more: false, loading: true, error: null };

/** Searches again a moment after `query` has changed. */
export function useSearch<Q extends object, T extends { id: string }>(
  query: Q,
  search: (query: Q & { page: number }) => Promise<SearchPage<T>>,
) {
  const [results, setResults] = useState<Results<T>>(START);
  // Answers to an older search are ignored.
  const current = useRef(0);
  const key = JSON.stringify(query);

  async function load(page: number, before: T[]) {
    const mine = ++current.current;
    setResults({ ...START, items: before, page: page - 1 });
    try {
      const found = await search({ ...(JSON.parse(key) as Q), page });
      if (mine !== current.current) return;
      // New wallpapers can move old ones to the next page.
      const known = new Set(before.map(({ id }) => id));
      const items = [...before, ...found.items.filter((i) => !known.has(i.id))];
      setResults({
        items,
        page,
        more: found.more,
        loading: false,
        error: null,
      });
    } catch (reason) {
      if (mine !== current.current) return;
      setResults({
        items: before,
        page: page - 1,
        more: true,
        loading: false,
        error: String(reason),
      });
    }
  }

  useEffect(() => {
    const requests = current;
    const timer = window.setTimeout(() => void load(1, []), DELAY_MS);
    return () => {
      window.clearTimeout(timer);
      requests.current++;
    };
    // `key` stands for the query, and `search` never changes.
  }, [key]);

  return {
    ...results,
    loadMore: () => void load(results.page + 1, results.items),
  };
}
