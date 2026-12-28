import { t } from '@/i18n';
import { Select } from '@/components/ui/select';
import type { Profiles } from '@/services/backend';

export function ThemeSelect({
  label,
  data,
  selected,
  onChange,
}: {
  label: string;
  data: Profiles;
  selected: number;
  onChange: (id: number) => void;
}) {
  return (
    <Select
      label={label}
      className="w-57 shrink-0"
      value={String(selected)}
      options={data.profiles.map(({ id, name }) => ({
        value: String(id),
        label: name,
        tag: id === data.active ? t('Active') : undefined,
      }))}
      onChange={(id) => onChange(Number(id))}
    />
  );
}
