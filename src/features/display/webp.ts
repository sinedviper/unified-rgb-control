import { t } from '@/i18n';
export interface WebpFrame {
  /** A WebP file with one picture. */
  file: Uint8Array;
  milliseconds: number;
}

const HEADER_SIZE = 12;
const PICTURE_CHUNKS = ['ALPH', 'VP8 ', 'VP8L'];
/** The frame replaces the one before instead of being drawn over it. */
const NO_BLENDING = 2;
const ANIMATION = 2;

/**
 * Joins pictures to an animation that repeats forever. See
 * https://developers.google.com/speed/webp/docs/riff_container
 */
export function animatedWebp(
  width: number,
  height: number,
  frames: WebpFrame[],
): Uint8Array<ArrayBuffer> {
  const size = [...uint24(width - 1), ...uint24(height - 1)];
  const body = [
    text('WEBP'),
    ...chunk('VP8X', [bytes(ANIMATION, 0, 0, 0, ...size)]),
    ...chunk('ANIM', [new Uint8Array(6)]),
    ...frames.flatMap(({ file, milliseconds }) =>
      chunk('ANMF', [
        bytes(
          ...[0, 0, 0, 0, 0, 0],
          ...size,
          ...uint24(milliseconds),
          NO_BLENDING,
        ),
        ...pictureOf(file),
      ]),
    ),
  ];
  const parts = chunk('RIFF', body);
  const result = new Uint8Array(lengthOf(parts));
  let position = 0;
  for (const part of parts) {
    result.set(part, position);
    position += part.length;
  }
  return result;
}

/** The chunks with the picture itself. */
function pictureOf(file: Uint8Array): Uint8Array[] {
  const view = new DataView(file.buffer, file.byteOffset, file.byteLength);
  const found: Uint8Array[] = [];
  let position = HEADER_SIZE;
  while (position + 8 <= file.length) {
    const name = String.fromCharCode(...file.subarray(position, position + 4));
    const length = view.getUint32(position + 4, true);
    const end = position + 8 + length + (length % 2);
    if (PICTURE_CHUNKS.includes(name)) found.push(file.subarray(position, end));
    position = end;
  }
  if (found.length === 0) throw new Error(t('A frame could not be converted'));
  return found;
}

function chunk(name: string, content: Uint8Array[]): Uint8Array[] {
  const length = lengthOf(content);
  const header = new Uint8Array(8);
  header.set(text(name));
  new DataView(header.buffer).setUint32(4, length, true);
  const padding = length % 2 === 0 ? [] : [new Uint8Array(1)];
  return [header, ...content, ...padding];
}

function lengthOf(parts: Uint8Array[]) {
  return parts.reduce((sum, part) => sum + part.length, 0);
}

function uint24(value: number) {
  return [value & 0xff, (value >> 8) & 0xff, (value >> 16) & 0xff];
}

function bytes(...values: number[]) {
  return Uint8Array.from(values);
}

function text(value: string) {
  return new TextEncoder().encode(value);
}
