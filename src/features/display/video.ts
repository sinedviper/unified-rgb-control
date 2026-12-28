import { t } from '@/i18n';
import type { DisplaySize } from '@/services/backend';
import { animatedWebp, type WebpFrame } from './webp';

/** The backend takes at most 900 frames and 64 MB. */
const MAX_FRAMES = 900;
const MAX_BYTES = 60 * 1024 * 1024;
/** The display shows up to about 38. */
const MAX_FPS = 30;
const MIN_FPS = 15;
/** Longer videos are cut. */
const MAX_SECONDS = MAX_FRAMES / MIN_FPS;

const BEST_QUALITY = 0.85;
const WORST_QUALITY = 0.4;
/** Frames that are compressed at the same time. */
const MAX_WAITING = 4;
const TIMEOUT_MS = 15_000;

/** Turns a video into an animated WebP picture of the display's size. */
export async function convertVideo(
  data: ArrayBuffer,
  display: DisplaySize,
  signal: AbortSignal,
  onProgress: (percent: number) => void,
): Promise<{ picture: Uint8Array; isCut: boolean }> {
  const url = URL.createObjectURL(new Blob([data], { type: 'video/webm' }));
  const video = document.createElement('video');
  video.muted = true;
  video.preload = 'auto';
  try {
    video.src = url;
    await until(video, 'loadeddata');
    return await convert(video, display, signal, onProgress);
  } finally {
    video.removeAttribute('src');
    video.load();
    URL.revokeObjectURL(url);
  }
}

async function convert(
  video: HTMLVideoElement,
  display: DisplaySize,
  signal: AbortSignal,
  onProgress: (percent: number) => void,
) {
  const { videoWidth, videoHeight } = video;
  if (!videoWidth || !videoHeight) throw new Error(t('This file has no video'));
  // Just covers the display, and small videos are not enlarged.
  const scale = Math.min(
    1,
    Math.max(display.width / videoWidth, display.height / videoHeight),
  );
  const width = Math.max(1, Math.round(videoWidth * scale));
  const height = Math.max(1, Math.round(videoHeight * scale));
  const canvas = new OffscreenCanvas(width, height);
  const context = canvas.getContext('2d', { alpha: false });
  if (!context) throw new Error(t('The video could not be converted'));

  const duration = await durationOf(video);
  const seconds = Math.min(duration, MAX_SECONDS);
  const fps = Math.min(MAX_FPS, Math.max(MIN_FPS, MAX_FRAMES / seconds));
  const count = Math.min(MAX_FRAMES, Math.max(1, Math.round(seconds * fps)));
  const frames: Promise<WebpFrame>[] = [];
  let quality = BEST_QUALITY;
  for (let index = 0; index < count; index++) {
    signal.throwIfAborted();
    // The middle of a frame, so that rounding cannot pick its neighbor.
    const seeked = until(video, 'seeked');
    video.currentTime = (index + 0.5) / fps;
    await seeked;
    context.drawImage(video, 0, 0, width, height);
    // Rounds the sum instead of every delay, so that the speed stays right.
    const start = Math.round((index * 1000) / fps);
    const end = Math.round(((index + 1) * 1000) / fps);
    // Takes a copy of the canvas at once, and works while the video moves on.
    const frame = canvas
      .convertToBlob({ type: 'image/webp', quality })
      .then(async (picture) => {
        if (picture.size > MAX_BYTES / count) {
          quality = Math.max(WORST_QUALITY, quality - 0.05);
        }
        const file = new Uint8Array(await picture.arrayBuffer());
        return { file, milliseconds: end - start };
      });
    frame.catch(() => {}); // Reported by the `await` below.
    frames.push(frame);
    await frames[index - MAX_WAITING];
    onProgress(Math.round(((index + 1) / count) * 100));
  }
  return {
    picture: animatedWebp(width, height, await Promise.all(frames)),
    isCut: duration > MAX_SECONDS + 0.5,
  };
}

/** Recorded videos often do not tell how long they are until the end is read. */
async function durationOf(video: HTMLVideoElement) {
  if (!Number.isFinite(video.duration)) {
    const seeked = until(video, 'seeked');
    video.currentTime = Number.MAX_SAFE_INTEGER;
    await seeked;
  }
  const seconds = Number.isFinite(video.duration)
    ? video.duration
    : video.currentTime;
  if (!(seconds > 0)) throw new Error(t('The video is empty'));
  return seconds;
}

function until(video: HTMLVideoElement, event: 'loadeddata' | 'seeked') {
  return new Promise<void>((resolve, reject) => {
    const listeners = new AbortController();
    const { signal } = listeners;
    const fail = () => {
      listeners.abort();
      reject(new Error(t('The video is damaged or has an unknown format')));
    };
    const timer = window.setTimeout(fail, TIMEOUT_MS);
    signal.addEventListener('abort', () => window.clearTimeout(timer));
    video.addEventListener('error', fail, { signal });
    video.addEventListener(
      event,
      () => {
        listeners.abort();
        resolve();
      },
      { signal },
    );
  });
}
