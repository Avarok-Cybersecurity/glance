// A generated image for the cases that need a resource that loads (object-alt: an <object>
// whose data loads shows the image, not its fallback content): `/media/pixel.png`, a 1x1
// opaque black PNG. Any other path under /media/ that is not a WAV (wav.mjs) is not served.
const PIXEL = Buffer.from(
  'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==',
  'base64',
);

/** The PNG a URL path names, or undefined. */
export function pngFor(path) {
  return path === '/media/pixel.png' ? PIXEL : undefined;
}
