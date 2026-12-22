// robots.txt per RFC 9309: group selection by product token, longest-match rules with allow
// winning ties, `*` and `$` patterns, and the status-code fallbacks of section 2.3.1.
import { TRY } from './config.js';

/** The rules that apply to one agent. JSON-serialisable: it is stored with the crawl. */
export interface RobotsRules {
  allow: string[];
  disallow: string[];
}

interface Group {
  agents: string[];
  allow: string[];
  disallow: string[];
  sawRule: boolean;
}

/** The product token: the agent name up to the first `/` or whitespace, lower-cased. */
const productToken = (agent: string): string => (agent.trim().split(/[\s/]/)[0] ?? '').toLowerCase();

const UNRESERVED = /^[A-Za-z0-9\-._~]$/;
const encoder = new TextEncoder();

/**
 * RFC 9309 2.2.2: percent-encoded unreserved characters are decoded, other escapes have their
 * hex upper-cased, and characters outside printable ASCII are UTF-8 percent-encoded, so that a
 * rule and a path written with different encodings compare equal.
 */
export function normalisePath(path: string): string {
  let out = '';
  for (let i = 0; i < path.length; i++) {
    const ch = path[i] ?? '';
    const hex = path.slice(i + 1, i + 3);
    if (ch === '%' && /^[0-9A-Fa-f]{2}$/.test(hex)) {
      const decoded = String.fromCharCode(parseInt(hex, 16));
      out += UNRESERVED.test(decoded) ? decoded : `%${hex.toUpperCase()}`;
      i += 2;
      continue;
    }
    const code = ch.codePointAt(0) ?? 0;
    if (code <= 0x20 || code >= 0x7f) {
      const cp = path.codePointAt(i) ?? code;
      const chars = String.fromCodePoint(cp);
      for (const byte of encoder.encode(chars)) out += `%${byte.toString(16).toUpperCase().padStart(2, '0')}`;
      i += chars.length - 1;
      continue;
    }
    out += ch;
  }
  return out;
}

function truncateToBytes(text: string, maxBytes: number): string {
  if (text.length * 3 <= maxBytes) return text;
  const bytes = encoder.encode(text);
  return bytes.length <= maxBytes ? text : new TextDecoder().decode(bytes.subarray(0, maxBytes));
}

function parseGroups(text: string): Group[] {
  const groups: Group[] = [];
  let current: Group | undefined;
  const body = truncateToBytes(text.startsWith('﻿') ? text.slice(1) : text, TRY.crawl.robotsMaxBytes);
  for (const rawLine of body.split(/\r\n|\r|\n/)) {
    const line = (rawLine.split('#')[0] ?? '').trim();
    const colon = line.indexOf(':');
    if (colon < 0) continue;
    const key = line.slice(0, colon).trim().toLowerCase();
    const value = line.slice(colon + 1).trim();
    if (key === 'user-agent') {
      if (current === undefined || current.sawRule) {
        current = { agents: [], allow: [], disallow: [], sawRule: false };
        groups.push(current);
      }
      current.agents.push(value === '*' ? '*' : productToken(value));
    } else if ((key === 'allow' || key === 'disallow') && current !== undefined) {
      current.sawRule = true;
      if (value !== '') current[key].push(normalisePath(value));
    }
  }
  return groups;
}

/** The rules of the groups matching `agent`'s product token, or of the `*` groups when none does. */
export function parseRobots(text: string, agent: string): RobotsRules {
  const token = productToken(agent);
  if (token === '' || token === '*') throw new Error(`robots.txt agent must be a product token, got "${agent}"`);
  const groups = parseGroups(text);
  const own = groups.filter((g) => g.agents.includes(token));
  const chosen = own.length > 0 ? own : groups.filter((g) => g.agents.includes('*'));
  return { allow: chosen.flatMap((g) => g.allow), disallow: chosen.flatMap((g) => g.disallow) };
}

function patternMatches(pattern: string, path: string): boolean {
  const anchored = pattern.endsWith('$');
  const body = anchored ? pattern.slice(0, -1) : pattern;
  const source = body
    .split('*')
    .map((part) => part.replace(/[.+?^${}()|[\]\\]/g, '\\$&'))
    .join('.*');
  return new RegExp(`^${source}${anchored ? '$' : ''}`).test(path);
}

function longestMatch(patterns: readonly string[], path: string): number {
  let best = -1;
  for (const p of patterns) if (p.length > best && patternMatches(p, path)) best = p.length;
  return best;
}

/** Whether `pathAndQuery` (path plus optional `?query`) may be fetched under `rules`. */
export function isAllowed(rules: RobotsRules, pathAndQuery: string): boolean {
  const raw = pathAndQuery === '' ? '/' : pathAndQuery;
  if (!raw.startsWith('/')) throw new Error(`robots.txt check needs a path starting with "/", got "${pathAndQuery}"`);
  if (raw.split('?')[0] === '/robots.txt') return true;
  const path = normalisePath(raw);
  const disallow = longestMatch(rules.disallow, path);
  if (disallow < 0) return true;
  return longestMatch(rules.allow, path) >= disallow;
}

/**
 * The rules implied by fetching /robots.txt (RFC 9309 2.3.1): 2xx is parsed; 3xx (a redirect chain
 * that was not followed to the end) and 4xx mean no rules; 5xx, a 1xx or no answer at all
 * (status 0, or no body) mean the whole site is disallowed.
 */
export function robotsFromStatus(status: number, text: string | null, agent: string): RobotsRules {
  if (!Number.isInteger(status) || (status !== 0 && (status < 100 || status > 599))) throw new Error(`invalid HTTP status ${status}`);
  if (status >= 200 && status < 300 && text !== null) return parseRobots(text, agent);
  if (status >= 300 && status < 500) return { allow: [], disallow: [] };
  return { allow: [], disallow: ['/'] };
}
