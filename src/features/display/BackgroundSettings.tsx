import { Crop, FolderOpen, Search, X } from 'lucide-react';
import { t } from '@/i18n';
import { Button } from '@/components/ui/button';

/** What is behind the layers. */
export function BackgroundSettings({
  hasPicture,
  disabled,
  onChoose,
  onSearch,
  onCrop,
  onRemove,
}: {
  hasPicture: boolean;
  disabled: boolean;
  onChoose: () => void;
  onSearch: () => void;
  onCrop: () => void;
  onRemove: () => void;
}) {
  return (
    <>
      <h2 className="lab">{t('Background')}</h2>
      <Button variant="outline" disabled={disabled} onClick={onChoose}>
        <FolderOpen />
        {t('Choose file')}
      </Button>
      <Button variant="outline" disabled={disabled} onClick={onSearch}>
        <Search />
        {t('Find online')}
      </Button>
      {hasPicture && (
        <>
          <Button variant="outline" disabled={disabled} onClick={onCrop}>
            <Crop />
            {t('Choose visible area')}
          </Button>
          <Button variant="ghost" disabled={disabled} onClick={onRemove}>
            <X />
            {t('Remove picture')}
          </Button>
        </>
      )}
      <p className="small muted">
        {t(
          'PNG, JPEG, BMP, WebP, GIF, or an MP4, MOV or WebM video of up to a minute. Sound is left out.',
        )}
      </p>
    </>
  );
}
