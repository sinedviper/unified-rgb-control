import type { Crop } from '@/services/backend';

const MAX_ZOOM = 8;

function clamp(value: number, min: number, max: number) {
  return Math.min(Math.max(value, min), max);
}

/**
 * `ratio` is the display's aspect ratio divided by the picture's. Areas are
 * fractions of the picture, so an area fits the display when its width is
 * `ratio` times its height.
 */
export function largestWidth(ratio: number) {
  return Math.min(1, ratio);
}

/** The area with the right shape that is closest to what was asked for. */
export function areaAt(
  x: number,
  y: number,
  width: number,
  ratio: number,
): Crop {
  const largest = largestWidth(ratio);
  const w = clamp(width, largest / MAX_ZOOM, largest);
  const h = w / ratio;
  return {
    x: clamp(x, 0, 1 - w),
    y: clamp(y, 0, 1 - h),
    width: w,
    height: h,
  };
}

/** 1 shows as much as possible. */
export function zoomOf(crop: Crop, ratio: number) {
  return largestWidth(ratio) / crop.width;
}

/** Changes the size around the center. */
export function zoomTo(crop: Crop, zoom: number, ratio: number): Crop {
  const width = largestWidth(ratio) / clamp(zoom, 1, MAX_ZOOM);
  return areaAt(
    crop.x + (crop.width - width) / 2,
    crop.y + (crop.height - width / ratio) / 2,
    width,
    ratio,
  );
}

/** Drags a corner to a point while the opposite corner stays in place. */
export function resizeFromCorner(
  crop: Crop,
  corner: { left: boolean; top: boolean },
  point: { x: number; y: number },
  ratio: number,
): Crop {
  const anchorX = corner.left ? crop.x + crop.width : crop.x;
  const anchorY = corner.top ? crop.y + crop.height : crop.y;
  const wanted = Math.max(
    corner.left ? anchorX - point.x : point.x - anchorX,
    (corner.top ? anchorY - point.y : point.y - anchorY) * ratio,
  );
  const room = Math.min(
    corner.left ? anchorX : 1 - anchorX,
    (corner.top ? anchorY : 1 - anchorY) * ratio,
  );
  const width = clamp(
    wanted,
    Math.min(largestWidth(ratio) / MAX_ZOOM, room),
    room,
  );
  return areaAt(
    corner.left ? anchorX - width : anchorX,
    corner.top ? anchorY - width / ratio : anchorY,
    width,
    ratio,
  );
}

export const maxZoom = MAX_ZOOM;
