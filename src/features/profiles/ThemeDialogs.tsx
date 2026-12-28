import { useState } from 'react';
import { useNavigate } from 'react-router';
import { t } from '@/i18n';
import { Button } from '@/components/ui/button';
import { Dialog } from '@/components/ui/dialog';
import { Field } from '@/components/ui/field';
import { Lcd } from '@/features/display/Lcd';
import { currentRig, themeRig } from '@/features/lamps/rig';
import { RigStrip } from '@/features/lamps/RigLamps';
import {
  deleteProfile,
  renameProfile,
  type DisplaySize,
  type Profile,
} from '@/services/backend';
import { useDeviceStore } from '@/stores/deviceStore';
import { useProfileStore } from '@/stores/profileStore';

interface Props {
  theme: Profile;
  onClose: () => void;
}

export function NewTheme({ onClose }: { onClose: () => void }) {
  const { create } = useProfileStore();
  const navigate = useNavigate();
  const devices = useDeviceStore((state) => state.devices);

  return (
    <NameDialog
      title={t('New theme')}
      confirm={t('Create theme')}
      onClose={onClose}
      onConfirm={async (name) => {
        const worked = await create(name);
        const { data } = useProfileStore.getState();
        if (worked && data?.active) {
          void navigate(`/themes/${data.active}/display`);
        }
      }}
    >
      <p className="muted">
        {t(
          'It starts with the lights you have on now. Add a display picture and a Windows look next.',
        )}
      </p>
      <RigStrip rig={currentRig(devices)} />
    </NameDialog>
  );
}

export function RenameTheme({ theme: { id, name }, onClose }: Props) {
  const { run } = useProfileStore();
  return (
    <NameDialog
      title={t('Rename {name}', { name })}
      confirm={t('Rename')}
      name={name}
      onClose={onClose}
      onConfirm={async (next) => {
        await run(id, () => renameProfile(id, next));
      }}
    />
  );
}

export function NameDialog({
  title,
  confirm,
  name: before = '',
  children,
  onClose,
  onConfirm,
}: {
  title: string;
  confirm: string;
  name?: string;
  children?: React.ReactNode;
  onClose: () => void;
  onConfirm: (name: string) => Promise<void>;
}) {
  const busy = useProfileStore((state) => state.busy);
  const [name, setName] = useState(before);
  const disabled = busy !== null || name.trim() === '';

  async function submit() {
    if (disabled) return;
    await onConfirm(name);
    onClose();
  }

  return (
    <Dialog
      title={title}
      onClose={onClose}
      footer={
        <>
          <Button variant="outline" onClick={onClose}>
            {t('Cancel')}
          </Button>
          <Button disabled={disabled} onClick={() => void submit()}>
            {confirm}
          </Button>
        </>
      }
    >
      <Field
        label={t('Name')}
        placeholder={t('Name')}
        data-first
        maxLength={40}
        value={name}
        onChange={(event) => setName(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === 'Enter') void submit();
        }}
      />
      {children}
    </Dialog>
  );
}

export function ReplaceLights({ theme, onClose }: Props) {
  const { busy, saveLights } = useProfileStore();
  const devices = useDeviceStore((state) => state.devices);
  const before = themeRig(theme.lights, devices);
  return (
    <Dialog
      title={t('Replace the colors of {name}?', { name: theme.name })}
      onClose={onClose}
      footer={
        <>
          <Button data-first variant="outline" onClick={onClose}>
            {t('Cancel')}
          </Button>
          <Button
            disabled={busy !== null}
            onClick={async () => {
              await saveLights(theme.id);
              onClose();
            }}
          >
            {t('Replace colors')}
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-2">
        <span className="small muted">{t('Now')}</span>
        <RigStrip rig={before} />
        <span className="small muted mt-1.5">{t('After')}</span>
        <RigStrip
          rig={[
            ...currentRig(devices),
            // They keep their lights.
            ...before.filter(({ missing }) => missing),
          ]}
        />
      </div>
    </Dialog>
  );
}

export function DeleteTheme({
  theme,
  display,
  onClose,
}: Props & { display: DisplaySize }) {
  const { busy, run } = useProfileStore();
  const devices = useDeviceStore((state) => state.devices);
  const { id, name } = theme;
  return (
    <Dialog
      title={t('Delete {name}?', { name })}
      onClose={onClose}
      footer={
        <>
          <Button data-first variant="outline" onClick={onClose}>
            {t('Cancel')}
          </Button>
          <Button
            variant="destructive"
            disabled={busy !== null}
            onClick={async () => {
              await run(id, () => deleteProfile(id));
              onClose();
            }}
          >
            <span className="max-w-50 truncate">
              {t('Delete {name}', { name })}
            </span>
          </Button>
        </>
      }
    >
      <p className="muted">
        {t(
          'Its colors, display and Windows look are removed. Your PC keeps the look it has now. This cannot be undone.',
        )}
      </p>
      <div className="grid grid-cols-[120px_1fr] items-center gap-3.5">
        <Lcd theme={theme} display={display} />
        <RigStrip rig={themeRig(theme.lights, devices)} />
      </div>
    </Dialog>
  );
}
