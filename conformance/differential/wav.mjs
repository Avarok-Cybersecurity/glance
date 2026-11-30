// Tiny generated audio for the media cases, so no third-party media is needed: a mono 8 kHz
// 8-bit PCM WAV of a quiet 440 Hz tone. `tone-<seconds>s.wav` names a file of that length;
// `tone-<seconds>s-slow.wav` is the same file served late, so only a run that preloads media
// metadata sees its duration.
const RATE = 8000;

export function wav(seconds) {
  const samples = Math.round(RATE * seconds);
  const b = Buffer.alloc(44 + samples);
  b.write('RIFF', 0, 'ascii');
  b.writeUInt32LE(36 + samples, 4);
  b.write('WAVE', 8, 'ascii');
  b.write('fmt ', 12, 'ascii');
  b.writeUInt32LE(16, 16); // fmt chunk size
  b.writeUInt16LE(1, 20); // PCM
  b.writeUInt16LE(1, 22); // mono
  b.writeUInt32LE(RATE, 24);
  b.writeUInt32LE(RATE, 28); // byte rate: 1 byte per sample
  b.writeUInt16LE(1, 32); // block align
  b.writeUInt16LE(8, 34); // bits per sample
  b.write('data', 36, 'ascii');
  b.writeUInt32LE(samples, 40);
  for (let i = 0; i < samples; i++) b[44 + i] = 128 + Math.round(16 * Math.sin((2 * Math.PI * 440 * i) / RATE));
  return b;
}

/** Milliseconds a `-slow` file is held back: longer than a run takes without preloading. */
export const SLOW_MS = 1500;

/** The WAV a `tone-<seconds>s[-slow].wav` URL path names and its delay, or undefined. */
export function wavFor(path) {
  const m = /\/media\/tone-(\d+(?:\.\d+)?)s(-slow)?\.wav$/.exec(path);
  return m === null ? undefined : { body: wav(Number(m[1])), delay: m[2] === undefined ? 0 : SLOW_MS };
}
