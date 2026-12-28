import { Navigate } from 'react-router';
import { Page } from '@/components/Page';
import { Lighting } from '@/features/lighting/Lighting';
import { useProfileStore } from '@/stores/profileStore';
import { useEffect } from 'react';

/** Lights without a theme, for example to create the first one from them. */
export function LightingPage() {
  const { data, load } = useProfileStore();

  useEffect(() => {
    void load();
  }, [load]);

  if (!data) return null;
  if (data.active !== null) {
    return <Navigate to={`/themes/${data.active}/lighting`} replace />;
  }
  return (
    <Page title="Lighting" back={{ to: '/themes', label: 'Back to Themes' }}>
      <Lighting />
    </Page>
  );
}
