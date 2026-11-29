// Built-in reporters (api-reporters.md) and the reporter registry.
import { failureSummary, type SummaryHeaders } from './messages.js';
import type {
  Environment, NodeSpec, RawCheck, RawNode, RawRule, ReporterFn, ReporterOptions,
} from './reporter-types.js';

type Group = 'passes' | 'incomplete' | 'violations';

function related(n: NodeSpec, o: ReporterOptions): Record<string, unknown> {
  const out: Record<string, unknown> = { html: n.source };
  if (n.element !== undefined) out.element = n.element;
  if (o.selectors !== false) {
    out.target = n.selector;
    if (o.ancestry === true) out.ancestry = n.ancestry;
    if (o.xpath === true) out.xpath = n.xpath;
  }
  return out;
}

function check(c: RawCheck, o: ReporterOptions): Record<string, unknown> {
  const out: Record<string, unknown> = { id: c.id, data: c.data, relatedNodes: c.relatedNodes.map((r) => related(r, o)) };
  if (c.impact !== undefined) out.impact = c.impact;
  out.message = c.message;
  return out;
}

function node(n: RawNode, o: ReporterOptions, summary: SummaryHeaders | null): Record<string, unknown> {
  const out: Record<string, unknown> = {
    any: n.any.map((c) => check(c, o)),
    all: n.all.map((c) => check(c, o)),
    none: n.none.map((c) => check(c, o)),
    impact: n.impact,
    html: n.node.source,
  };
  if (n.node.element !== undefined) out.element = n.node.element;
  if (o.selectors !== false) out.target = n.node.selector;
  if (o.ancestry === true) out.ancestry = n.node.ancestry;
  if (o.xpath === true) out.xpath = n.node.xpath;
  if (summary !== null) out.failureSummary = failureSummary(summary, n.any, n.all, n.none);
  return out;
}

function rule(r: RawRule, nodes: unknown[], withError: boolean): Record<string, unknown> {
  const out: Record<string, unknown> = { id: r.id, impact: r.impact };
  if (withError && r.error !== undefined) out.error = r.error;
  return { ...out, tags: [...r.tags], description: r.description, help: r.help, helpUrl: r.helpUrl, nodes };
}

function results(raw: RawRule[], o: ReporterOptions, env: Environment, v1: SummaryHeaders | null, onlyViolations: boolean) {
  const groups: Record<'inapplicable' | Group, unknown[]> = { inapplicable: [], passes: [], incomplete: [], violations: [] };
  for (const r of raw) {
    if (r.passes.length + r.incomplete.length + r.violations.length === 0) {
      groups.inapplicable.push(rule(r, [], false));
      continue;
    }
    for (const g of ['passes', 'incomplete', 'violations'] as const) {
      if (r[g].length === 0) continue;
      const summary = g === 'passes' ? null : v1;
      groups[g].push(rule(r, r[g].map((n) => node(n, o, summary)), g === 'incomplete'));
    }
  }
  const toolOptions = { ...o };
  delete toolOptions.environmentData;
  const head = { ...env, toolOptions };
  if (onlyViolations) return { ...head, violations: groups.violations };
  return { ...head, ...groups };
}

/** Registered reporters; built-ins read the environment of the run being reported. */
export class Reporters {
  private readonly map = new Map<string, ReporterFn>();
  env: Environment | null = null;

  constructor(headers: () => SummaryHeaders) {
    const env = (): Environment => {
      if (this.env === null) throw new Error('glance: reporter called outside a run');
      return this.env;
    };
    this.map.set('v1', (raw, o, resolve) => resolve(results(raw, o, env(), headers(), false)));
    this.map.set('v2', (raw, o, resolve) => resolve(results(raw, o, env(), null, false)));
    this.map.set('no-passes', (raw, o, resolve) => resolve(results(raw, o, env(), null, true)));
    this.map.set('raw', (raw, _o, resolve) => resolve(raw));
    this.map.set('rawEnv', (raw, _o, resolve) => resolve({ raw, env: env() }));
  }

  add(name: string, fn: ReporterFn): void {
    this.map.set(name, fn);
  }

  has(name: string): boolean {
    return this.map.has(name);
  }

  /** The reporter a run uses: the named one, else the default, else v1 (api-reporters.md). */
  resolve(name: unknown, fallback: string | ReporterFn): string | ReporterFn {
    if (typeof name === 'function') return name as ReporterFn;
    if (typeof name === 'string' && this.map.has(name)) return name;
    if (typeof fallback === 'function') return fallback;
    return this.map.has(fallback) ? fallback : 'v1';
  }

  fn(r: string | ReporterFn): ReporterFn {
    if (typeof r === 'function') return r;
    const found = this.map.get(r);
    if (found === undefined) throw new Error(`glance: reporter ${r} missing`);
    return found;
  }
}
