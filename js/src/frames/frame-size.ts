// A frame context's `size` and what a frame reads from it. Each side is the frame element's
// `width` or `height` attribute when that parses as an HTML dimension value, and the side of
// its border box otherwise (frame-focusable-content cases 23-53: `width="1" height="1"` is
// 1 x 1 whatever its CSS box, a CSS-sized 1px frame is its border box). A frame whose size
// covers less than 2 square pixels is too small to show content (ACT akn7bn inapplicable 3).
import { isFrameContext } from './context.js';

export interface FrameSize {
  width: number;
  height: number;
}

const MIN_AREA = 2;

/** HTML "rules for parsing dimension values", digits and an optional fraction; null on failure. */
export function parseDimension(value: string | null): number | null {
  if (value === null) return null;
  const m = /^[\t\n\f\r ]*(\d+(?:\.\d+)?)/.exec(value);
  return m === null ? null : Number(m[1]);
}

export function frameSize(el: Element): FrameSize {
  const box = el.getBoundingClientRect();
  return {
    width: parseDimension(el.getAttribute('width')) ?? box.width,
    height: parseDimension(el.getAttribute('height')) ?? box.height,
  };
}

/** Whether the frame hosting the window `context` was made for can show content; true for a
 * context that is not a frame context (the window the run started in). */
export function hostShown(context: unknown): boolean {
  if (!isFrameContext(context)) return true;
  const size = (context as { size?: unknown }).size;
  const side = (k: 'width' | 'height'): number => {
    const v = typeof size === 'object' && size !== null ? (size as Record<string, unknown>)[k] : undefined;
    if (typeof v !== 'number') throw new TypeError('glance: a frame context without a numeric size');
    return v;
  };
  return side('width') * side('height') >= MIN_AREA;
}
