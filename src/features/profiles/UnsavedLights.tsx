import { t } from '@/i18n';
import { Button } from '@/components/ui/button';
import { Dialog } from '@/components/ui/dialog';
import { useProfileStore } from '@/stores/profileStore';

/** Asks before another theme replaces lights that are not saved. */
export function UnsavedLights() {
  const { data, asking, busy, applyNow, cancelApply, saveLights } =
    useProfileStore();
  const active = data?.profiles.find((p) => p.id === data.active);
  const next = data?.profiles.find((p) => p.id === asking);
  if (!active || !next) return null;
  const disabled = busy !== null;

  return (
    <Dialog
      title={t('Save your lights in {name}?', { name: active.name })}
      onClose={cancelApply}
      footer={
        <>
          <Button data-first variant="outline" onClick={cancelApply}>
            {t('Cancel')}
          </Button>
          <Button
            variant="outline"
            disabled={disabled}
            onClick={() => void applyNow(next.id)}
          >
            {t('Do not save')}
          </Button>
          <Button
            disabled={disabled}
            onClick={async () => {
              if (await saveLights(active.id)) await applyNow(next.id);
              else cancelApply(); // The page shows what went wrong.
            }}
          >
            {t('Save')}
          </Button>
        </>
      }
    >
      <p className="muted">
        {t(
          'You changed lights that are not in {name} yet. They are lost when you switch to {next} without saving.',
          { name: active.name, next: next.name },
        )}
      </p>
    </Dialog>
  );
}
