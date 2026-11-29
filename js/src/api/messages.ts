// Message templates (results-semantics.md): ${data}, ${data.prop}, singular/plural by array
// length, and messageKey maps with a default.
import type { MessageTemplate } from '../generated/rules.js';
import { RULES_FILE } from './meta.js';

export type Outcome = 'passed' | 'failed' | 'cantTell';

function pick(t: MessageTemplate, data: unknown): string {
  if (typeof t === 'string') return t;
  if (Array.isArray(data) && 'singular' in t && 'plural' in t) {
    return data.length === 1 ? (t.singular ?? '') : (t.plural ?? '');
  }
  const key = typeof data === 'object' && data !== null ? (data as { messageKey?: unknown }).messageKey : undefined;
  const chosen = typeof key === 'string' ? t[key] : undefined;
  const fallback = t.default;
  if (chosen !== undefined) return chosen;
  if (fallback === undefined) throw new Error('glance: message map without a default');
  return fallback;
}

function show(v: unknown): string {
  if (Array.isArray(v)) return v.map(show).join(', ');
  if (typeof v === 'string' || typeof v === 'number' || typeof v === 'boolean') return String(v);
  return '';
}

export function render(t: MessageTemplate, data: unknown): string {
  return pick(t, data).replace(/\$\{\s*data(?:\.([\w$]+))?\s*\}/g, (_, prop: string | undefined) => {
    if (prop === undefined) return show(data);
    if (typeof data !== 'object' || data === null) return '';
    return show((data as Record<string, unknown>)[prop]);
  });
}

export interface ResolvedMessages {
  pass: MessageTemplate | undefined;
  fail: MessageTemplate | undefined;
  incomplete: MessageTemplate | undefined;
}

/** A check's message for an outcome; a missing message falls back to glance's generic text. */
export function checkMessage(m: ResolvedMessages, outcome: Outcome, data: unknown): string {
  const t = outcome === 'passed' ? m.pass : outcome === 'failed' ? m.fail : m.incomplete;
  return t === undefined ? RULES_FILE.incompleteFallback : render(t, data);
}

interface Listed { readonly message: string }

export interface SummaryHeaders {
  readonly all: string;
  readonly any: string;
}

/** failureSummary: "fix all" (none, then all) before "fix any", each line indented. */
export function failureSummary(
  headers: SummaryHeaders, any: readonly Listed[], all: readonly Listed[], none: readonly Listed[],
): string {
  const parts: string[] = [];
  const fixAll = [...none, ...all];
  const lines = (xs: readonly Listed[]): string => xs.map((x) => `\n  ${x.message}`).join('');
  if (fixAll.length > 0) parts.push(`${headers.all}${lines(fixAll)}`);
  if (any.length > 0) parts.push(`${headers.any}${lines(any)}`);
  return parts.join('\n\n');
}
