import { useEffect, useState } from 'react';
import {
  getCropSource,
  getProfileLayers,
  type CropSource,
  type DisplaySize,
  type Layer,
  type Profile,
  type Readings,
} from '@/services/backend';
import { DisplayCanvas } from './DisplayCanvas';

/** What a profile shows on the display, with current readings. */
export function DisplayPreview({
  profile: { id, hasPicture },
  display,
  readings,
}: {
  profile: Profile;
  display: DisplaySize;
  readings: Readings | null;
}) {
  const [content, setContent] = useState<{
    layers: Layer[];
    picture: CropSource | null;
  }>({ layers: [], picture: null });

  useEffect(() => {
    let ignore = false;
    Promise.all([
      getProfileLayers(id),
      hasPicture ? getCropSource(id) : null,
    ]).then(
      ([layers, picture]) => !ignore && setContent({ layers, picture }),
      (reason: unknown) => console.error(reason),
    );
    return () => {
      ignore = true;
    };
  }, [id, hasPicture]);

  return (
    <div inert>
      <DisplayCanvas
        display={display}
        picture={content.picture}
        layers={content.layers}
        readings={readings}
        selected={null}
        onSelect={() => {}}
        onMove={() => {}}
      />
    </div>
  );
}
