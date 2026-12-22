// Checks on an address before anything is fetched from it: shape (scheme, port, credentials,
// host names and IP literals that can only reach private infrastructure), DNS answers, and
// redirect targets. A refusal is returned, not thrown: the caller shows its reason to the visitor.
import { TRY } from './config.js';
import { classifyIp, endsInNumber, parseIp } from './ip.js';

export interface Resolver {
  /** Every A and AAAA address of the host; throws when the name cannot be resolved. */
  resolve(host: string): Promise<readonly string[]>;
}

export type Verdict = { ok: true; url: URL } | { ok: false; reason: string };

const refuse = (reason: string): Verdict => ({ ok: false, reason });

/** "a loopback address", "an unspecified ... address": the reason with its indefinite article. */
const withArticle = (reason: string): string => `${/^(?:[aei]|o(?!ne)|u(?!ni))/i.test(reason) ? 'an' : 'a'} ${reason}`;

const REFUSED_SUFFIXES: readonly string[] = ['.localhost', '.internal', '.local', '.localdomain', '.home.arpa', '.onion'];

/** The host without IPv6 brackets or a trailing root dot. */
function bareHost(url: URL): string {
  const h = url.hostname;
  if (h.startsWith('[') && h.endsWith(']')) return h.slice(1, -1);
  return h.endsWith('.') ? h.slice(0, -1) : h;
}

function checkHostName(host: string): string | undefined {
  if (host === '') return 'the address has no host';
  if (host === 'localhost') return 'localhost is not scanned';
  const suffix = REFUSED_SUFFIXES.find((s) => host.endsWith(s));
  if (suffix !== undefined) return `names ending in ${suffix} are not reachable from the internet`;
  if (!host.includes('.')) return 'single-label host names are not reachable from the internet';
  return undefined;
}

/** Synchronous checks on the address alone, without DNS. */
export function checkUrlShape(input: string): Verdict {
  if (input.length > TRY.fetch.maxUrlLength) return refuse(`the address is longer than ${TRY.fetch.maxUrlLength} characters`);
  let url: URL;
  try {
    url = new URL(input);
  } catch {
    return refuse('not a valid absolute address');
  }
  if (url.protocol !== 'http:' && url.protocol !== 'https:') return refuse('only http and https addresses are scanned');
  if (url.username !== '' || url.password !== '') return refuse('addresses with a user name or password are not scanned');
  if (url.port !== '') return refuse('only the default ports (80 for http, 443 for https) are scanned');
  const host = bareHost(url);
  const ip = parseIp(host);
  if (ip !== undefined) {
    const cls = classifyIp(ip);
    return cls.public ? { ok: true, url } : refuse(`the address is ${withArticle(cls.reason)}`);
  }
  if (host.includes(':') || endsInNumber(host)) return refuse('the host is not a valid IP address');
  const nameProblem = checkHostName(host);
  return nameProblem === undefined ? { ok: true, url } : refuse(nameProblem);
}

/** checkUrlShape, then every DNS answer of a named host must be a public address. */
export async function checkUrl(input: string, resolver: Resolver): Promise<Verdict> {
  const shape = checkUrlShape(input);
  if (!shape.ok) return shape;
  const host = bareHost(shape.url);
  if (parseIp(host) !== undefined) return shape;
  let addresses: readonly string[];
  try {
    addresses = await resolver.resolve(host);
  } catch {
    return refuse(`could not resolve ${host}`);
  }
  if (addresses.length === 0) return refuse(`could not resolve ${host}: no addresses`);
  for (const address of addresses) {
    const ip = parseIp(address);
    if (ip === undefined) return refuse(`${host} resolves to something that is not an IP address`);
    const cls = classifyIp(ip);
    if (!cls.public) return refuse(`${host} resolves to ${withArticle(cls.reason)}`);
  }
  return shape;
}

/**
 * The target of redirect number `hops` (1 for the first) from `from`, shape-checked. The caller
 * runs checkUrl with DNS on the result before fetching it.
 */
export function resolveRedirect(from: URL, location: string | null, hops: number): Verdict {
  if (!Number.isInteger(hops) || hops < 1) throw new Error(`redirect hop count must be a positive integer, got ${hops}`);
  if (location === null || location.trim() === '') return refuse('a redirect without a Location header');
  if (hops > TRY.fetch.maxRedirects) return refuse('too many redirects');
  let target: URL;
  try {
    target = new URL(location, from);
  } catch {
    return refuse('a redirect to an invalid address');
  }
  return checkUrlShape(target.href);
}
