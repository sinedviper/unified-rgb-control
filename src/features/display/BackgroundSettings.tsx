import { Crop, FolderOpen, Search, X } from 'lucide-react';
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
      <h2 className="lab">Background</h2>
      <Button variant="outline" disabled={disabled} onClick={onChoose}>
        <FolderOpen />
        Choose file
      </Button>
      <Button variant="outline" disabled={disabled} onClick={onSearch}>
        <Search />
        Search pictures
      </Button>
      {hasPicture && (
        <>
          <Button variant="outline" disabled={disabled} onClick={onCrop}>
            <Crop />
            Choose visible area
          </Button>
          <Button variant="ghost" disabled={disabled} onClick={onRemove}>
            <X />
            Remove picture
          </Button>
        </>
      )}
      <p className="small muted">
        PNG, JPEG, BMP, WebP, GIF, or a WebM video of up to a minute. Sound is
        left out.
      </p>
    </>
  );
}
