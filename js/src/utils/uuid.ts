// axe.utils.uuid (api-utils.md): an RFC 4122 version-4 UUID. `opts.random` supplies the 16
// bytes; with `buf` the bytes are written into it at `offset` and `buf` is returned.

const hex = (b: number): string => b.toString(16).padStart(2, '0');

function bytes(opts: unknown): number[] {
  const given = typeof opts === 'object' && opts !== null ? (opts as { random?: unknown }).random : undefined;
  if (given !== undefined) {
    const arr = Array.from(given as ArrayLike<number>);
    if (arr.length < 16) throw new TypeError('uuid: `random` must hold 16 bytes');
    return arr.slice(0, 16);
  }
  const out = new Uint8Array(16);
  globalThis.crypto.getRandomValues(out);
  return Array.from(out);
}

export function uuid(opts?: unknown, buf?: number[] | Uint8Array, offset?: number): string | number[] | Uint8Array {
  const b = bytes(opts);
  b[6] = ((b[6] as number) & 0x0f) | 0x40;
  b[8] = ((b[8] as number) & 0x3f) | 0x80;
  if (buf !== undefined) {
    const at = offset ?? 0;
    for (let i = 0; i < 16; i++) buf[at + i] = b[i] as number;
    return buf;
  }
  const h = b.map(hex).join('');
  return `${h.slice(0, 8)}-${h.slice(8, 12)}-${h.slice(12, 16)}-${h.slice(16, 20)}-${h.slice(20)}`;
}

export function randomUuid(): string {
  return uuid() as string;
}
