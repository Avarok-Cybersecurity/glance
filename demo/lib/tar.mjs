// One file out of an npm package tarball (an uncompressed ustar archive), by its path. Pure: the
// add-on fetches, verifies and gunzips; this only walks the 512-byte headers to the named entry
// and returns its bytes, unread and unchanged.

const BLOCK = 512;

const field = (buf, start, length) => {
  const raw = buf.subarray(start, start + length);
  const end = raw.indexOf(0);
  return raw.subarray(0, end === -1 ? raw.length : end).toString('utf8');
};

/** The bytes of regular file `path` in `tar` (a Buffer); throws if it is not there exactly once. */
export function extractFile(tar, path) {
  const found = [];
  let at = 0;
  while (at + BLOCK <= tar.length) {
    const header = tar.subarray(at, at + BLOCK);
    if (header.every((b) => b === 0)) break;
    const name = field(header, 0, 100);
    const prefix = field(header, 345, 155);
    const full = prefix === '' ? name : `${prefix}/${name}`;
    const size = Number.parseInt(field(header, 124, 12).trim() || '0', 8);
    if (!Number.isFinite(size) || size < 0) throw new Error(`tar: bad size for ${full}`);
    const type = String.fromCharCode(header[156]);
    const body = at + BLOCK;
    if (body + size > tar.length) throw new Error(`tar: ${full} runs past the end of the archive`);
    if (full === path && (type === '0' || type === '\0')) found.push(tar.subarray(body, body + size));
    at = body + Math.ceil(size / BLOCK) * BLOCK;
  }
  if (found.length !== 1) throw new Error(`tar: expected exactly one ${path}, found ${found.length}`);
  return Buffer.from(found[0]);
}
