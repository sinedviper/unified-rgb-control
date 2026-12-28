import { useEffect, useState } from 'react';
import {
  getCropSource,
  getProfileLayers,
  getReadings,
  type CropSource,
  type DisplaySize,
  type Layer,
  type Profile,
  type Readings,
} from '@/services/backend';
import { DisplayCanvas } from './DisplayCanvas';

interface Content {
  layers: Layer[];
  picture: CropSource | null;
  /** The first picture of an animation. */
  still: CropSource | null;
  readings: Readings | null;
}

async function firstFrame(source: CropSource): Promise<CropSource> {
  const image = new Image();
  image.src = source.picture;
  await image.decode();
  const canvas = document.createElement('canvas');
  canvas.width = image.naturalWidth;
  canvas.height = image.naturalHeight;
  canvas.getContext('2d')!.drawImage(image, 0, 0);
  return { ...source, picture: canvas.toDataURL('image/jpeg', 0.92) };
}

async function loadContent({
  id,
  hasPicture,
  animated,
}: Profile): Promise<Content> {
  const [layers, picture, readings] = await Promise.all([
    getProfileLayers(id),
    hasPicture ? getCropSource(id) : null,
    getReadings().catch(() => null),
  ]);
  const still = picture && animated ? await firstFrame(picture) : picture;
  return { layers, picture, still, readings };
}

/** Covers its parent with what a profile shows on the display. */
export function DisplayPreview({
  profile,
  display,
  readings,
  play,
}: {
  profile: Profile;
  display: DisplaySize;
  /** Null keeps those from when it was opened. */
  readings: Readings | null;
  play: boolean;
}) {
  const [content, setContent] = useState<Content | null>(null);
  const { id, picture, hasPicture, animated } = profile;

  useEffect(() => {
    let ignore = false;
    loadContent(profile).then(
      (loaded) => !ignore && setContent(loaded),
      (reason: unknown) => console.error(reason),
    );
    return () => {
      ignore = true;
    };
    // The thumbnail changes with the readings, which is no reason to reload.
  }, [id, hasPicture, animated]);

  if (!content || !picture) return null;
  return (
    <div inert className="absolute inset-0">
      <DisplayCanvas
        className=""
        display={display}
        picture={play ? content.picture : content.still}
        layers={content.layers}
        readings={readings ?? content.readings}
        selected={null}
        onSelect={() => {}}
        onMove={() => {}}
      />
    </div>
  );
}
