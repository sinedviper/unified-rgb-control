import { useLanguage } from '@/i18n';
import type { Release } from './releases';

/** What is new, the newest version first. */
export function News({ releases }: { releases: Release[] }) {
  const language = useLanguage();
  return releases.map(({ version, changes }) => (
    <section key={version}>
      {releases.length > 1 && <h3 className="lab mb-1">{version}</h3>}
      <ul className="news">
        {(changes[language] ?? changes.en).map((change) => (
          <li key={change}>{change}</li>
        ))}
      </ul>
    </section>
  ));
}
