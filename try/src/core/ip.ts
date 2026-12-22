// IP address literals: parsing (the WHATWG URL host forms) and classification into public and
// non-public ranges, so the guard can refuse addresses a scan must never reach.
//
// parseIp returns undefined for anything that is not a valid literal, including IPv4-looking
// strings with an out-of-range part (e.g. "256.0.0.1", "0x100000000") and IPv6 with a zone id
// ("fe80::1%eth0"). The guard refuses such hosts separately (see endsInNumber), so an invalid
// literal is never mistaken for a hostname.

export type Ip = { v: 4; bytes: [number, number, number, number] } | { v: 6; words: number[] };
export type IpClass = { public: true } | { public: false; reason: string };

const DECIMAL = /^[0-9]+$/;
const HEX = /^[0-9a-f]*$/i;
const OCTAL = /^[0-7]+$/;
const HEX_GROUP = /^[0-9a-f]{1,4}$/i;
const DOTTED_QUAD = /^(0|[1-9][0-9]{0,2})\.(0|[1-9][0-9]{0,2})\.(0|[1-9][0-9]{0,2})\.(0|[1-9][0-9]{0,2})$/;

/** One IPv4 part per the WHATWG IPv4 number parser: 0x-hex, 0-octal or decimal. */
function parseV4Part(part: string): number | undefined {
  if (part === '') return undefined;
  if (/^0x/i.test(part)) {
    const digits = part.slice(2);
    if (!HEX.test(digits)) return undefined;
    return digits === '' ? 0 : parseInt(digits, 16);
  }
  if (part.length > 1 && part.startsWith('0')) {
    const digits = part.slice(1);
    return OCTAL.test(digits) ? parseInt(digits, 8) : undefined;
  }
  return DECIMAL.test(part) ? parseInt(part, 10) : undefined;
}

function parseV4(host: string): Ip | undefined {
  const parts = host.split('.');
  if (parts.length > 1 && parts[parts.length - 1] === '') parts.pop();
  if (parts.length < 1 || parts.length > 4) return undefined;
  const numbers: number[] = [];
  for (const part of parts) {
    const n = parseV4Part(part);
    if (n === undefined || !Number.isSafeInteger(n)) return undefined;
    numbers.push(n);
  }
  const last = numbers.pop();
  if (last === undefined) return undefined;
  if (numbers.some((n) => n > 255)) return undefined;
  if (last >= 256 ** (5 - parts.length)) return undefined;
  let value = last;
  numbers.forEach((n, i) => {
    value += n * 256 ** (3 - i);
  });
  return { v: 4, bytes: [Math.floor(value / 2 ** 24) % 256, Math.floor(value / 2 ** 16) % 256, Math.floor(value / 2 ** 8) % 256, value % 256] };
}

function parseGroups(text: string): number[] | undefined {
  if (text === '') return [];
  const groups = text.split(':');
  const words: number[] = [];
  for (const g of groups) {
    if (!HEX_GROUP.test(g)) return undefined;
    words.push(parseInt(g, 16));
  }
  return words;
}

function parseV6(raw: string): Ip | undefined {
  let host = raw;
  if (host.startsWith('[') && host.endsWith(']')) host = host.slice(1, -1);
  if (host.includes('%') || !host.includes(':')) return undefined;
  let tail: number[] = [];
  const lastColon = host.lastIndexOf(':');
  const lastGroup = host.slice(lastColon + 1);
  if (lastGroup.includes('.')) {
    const m = DOTTED_QUAD.exec(lastGroup);
    if (m === null) return undefined;
    const b = m.slice(1, 5).map((s) => parseInt(s, 10));
    if (b.some((n) => n > 255)) return undefined;
    tail = [(b[0] ?? 0) * 256 + (b[1] ?? 0), (b[2] ?? 0) * 256 + (b[3] ?? 0)];
    host = `${host.slice(0, lastColon + 1)}0:0`;
  }
  const halves = host.split('::');
  if (halves.length > 2) return undefined;
  const head = parseGroups(halves[0] ?? '');
  const rest = halves.length === 2 ? parseGroups(halves[1] ?? '') : [];
  if (head === undefined || rest === undefined) return undefined;
  const explicit = head.length + rest.length;
  let words: number[];
  if (halves.length === 2) {
    if (explicit > 7) return undefined;
    words = [...head, ...new Array<number>(8 - explicit).fill(0), ...rest];
  } else {
    if (explicit !== 8) return undefined;
    words = head;
  }
  if (tail.length === 2) words.splice(6, 2, ...tail);
  return { v: 6, words };
}

/** Parses an IPv4 (any WHATWG form) or IPv6 (bracketed or not) literal; undefined if it is not one. */
export function parseIp(host: string): Ip | undefined {
  if (host.includes(':') || host.startsWith('[')) return parseV6(host);
  return parseV4(host);
}

/** WHATWG "ends in a number": a host the URL parser would treat as IPv4, valid or not. */
export function endsInNumber(host: string): boolean {
  const parts = host.split('.');
  if (parts.length > 1 && parts[parts.length - 1] === '') parts.pop();
  const last = parts[parts.length - 1] ?? '';
  return DECIMAL.test(last) || /^0x[0-9a-f]*$/i.test(last);
}

const V4_RANGES: ReadonlyArray<readonly [number, number, number, string]> = [
  // [first octet, second octet, prefix length, reason]; the address is matched on its top bits.
  [0, 0, 8, 'unspecified ("this network") address'],
  [10, 0, 8, 'private network address'],
  [100, 64, 10, 'shared address space (CGNAT)'],
  [127, 0, 8, 'loopback address'],
  [169, 254, 16, 'link-local address (includes cloud metadata)'],
  [172, 16, 12, 'private network address'],
  [192, 168, 16, 'private network address'],
  [198, 18, 15, 'benchmarking address'],
  [224, 0, 4, 'multicast address'],
  [240, 0, 4, 'reserved address'],
];

const V4_24: ReadonlyArray<readonly [number, number, number, string]> = [
  [192, 0, 0, 'IETF protocol assignment address'],
  [192, 0, 2, 'documentation address'],
  [198, 51, 100, 'documentation address'],
  [203, 0, 113, 'documentation address'],
];

function classifyV4(b: readonly [number, number, number, number]): IpClass {
  const top16 = b[0] * 256 + b[1];
  for (const [o1, o2, len, reason] of V4_RANGES) {
    const shift = 16 - len;
    if (top16 >> shift === (o1 * 256 + o2) >> shift) return { public: false, reason };
  }
  for (const [o1, o2, o3, reason] of V4_24) {
    if (b[0] === o1 && b[1] === o2 && b[2] === o3) return { public: false, reason };
  }
  return { public: true };
}

function v4From(hi: number, lo: number): [number, number, number, number] {
  return [hi >> 8, hi & 0xff, lo >> 8, lo & 0xff];
}

function classifyV6(w: readonly number[]): IpClass {
  const word = (i: number): number => w[i] ?? 0;
  const zeroUpTo = (n: number): boolean => w.slice(0, n).every((x) => x === 0);
  if (zeroUpTo(8)) return { public: false, reason: 'unspecified address' };
  if (zeroUpTo(7) && word(7) === 1) return { public: false, reason: 'loopback address' };
  if (zeroUpTo(5) && word(5) === 0xffff) return classifyV4(v4From(word(6), word(7)));
  if (zeroUpTo(6)) return classifyV4(v4From(word(6), word(7)));
  if (word(0) === 0x64 && word(1) === 0xff9b && w.slice(2, 6).every((x) => x === 0)) return classifyV4(v4From(word(6), word(7)));
  if (word(0) === 0x2002) return classifyV4(v4From(word(1), word(2)));
  if (word(0) === 0x100 && word(1) === 0 && word(2) === 0 && word(3) === 0) return { public: false, reason: 'discard-only address' };
  if (word(0) === 0x2001 && word(1) === 0xdb8) return { public: false, reason: 'documentation address' };
  if ((word(0) & 0xffc0) === 0xfe80) return { public: false, reason: 'link-local address' };
  if ((word(0) & 0xffc0) === 0xfec0) return { public: false, reason: 'site-local address' };
  if ((word(0) & 0xfe00) === 0xfc00) return { public: false, reason: 'unique local address (includes cloud metadata)' };
  if ((word(0) & 0xff00) === 0xff00) return { public: false, reason: 'multicast address' };
  return { public: true };
}

/** Public, or the kind of non-public range the address is in. Embedded IPv4 is classified as IPv4. */
export function classifyIp(ip: Ip): IpClass {
  if (ip.v === 4) return classifyV4(ip.bytes);
  if (ip.words.length !== 8) throw new Error(`IPv6 address must have 8 words, got ${ip.words.length}`);
  return classifyV6(ip.words);
}
