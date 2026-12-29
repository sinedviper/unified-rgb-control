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

const BEST_QUALITY = 0.92;
const WORST_QUALITY = 0.4;
/** Frames that are compressed at the same time. */
const MAX_WAITING = 4;

/** Turns a video into an animated WebP picture of the display's size. */
export async function convertVideo(
  data: ArrayBuffer,
  display: DisplaySize,
  signal: AbortSignal,
  onProgress: (percent: number) => void,
): Promise<{ picture: Uint8Array; isCut: boolean }> {
  // Only loaded when it is needed.
  const { BufferSource, Input, MATROSKA, MP4, QTFF, VideoSampleSink, WEBM } =
    await import('mediabunny');
  const input = new Input({
    source: new BufferSource(data),
    formats: [MP4, QTFF, WEBM, MATROSKA],
  });
  try {
    const track = await input.getPrimaryVideoTrack().catch((reason) => {
      console.error(reason);
      throw new Error(t('The video is damaged or has an unknown format'));
    });
    if (!track) throw new Error(t('This file has no video'));
    if (!(await track.canDecode())) {
      throw new Error(
        t('Windows cannot play this video. Save it as MP4 with H.264.'),
      );
    }
    const videoWidth = await track.getDisplayWidth();
    const videoHeight = await track.getDisplayHeight();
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
    context.imageSmoothingQuality = 'high';

    const first = await track.getFirstTimestamp();
    const duration = (await track.computeDuration()) - first;
    if (!(duration > 0)) throw new Error(t('The video is empty'));
    const seconds = Math.min(duration, MAX_SECONDS);
    const fps = Math.min(MAX_FPS, Math.max(MIN_FPS, MAX_FRAMES / seconds));
    const count = Math.min(MAX_FRAMES, Math.max(1, Math.round(seconds * fps)));
    // The middle of a frame, so that rounding cannot pick its neighbor.
    const times = Array.from(
      { length: count },
      (_, index) => first + (index + 0.5) / fps,
    );

    const frames: Promise<WebpFrame>[] = [];
    let quality = BEST_QUALITY;
    for await (const sample of new VideoSampleSink(track).samplesAtTimestamps(
      times,
    )) {
      const index = frames.length;
      // Without a new picture the last one stays.
      if (sample) {
        sample.draw(context, 0, 0, width, height);
        sample.close();
      }
      signal.throwIfAborted();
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
  } finally {
    input.dispose();
  }
}
