// The public API object (the axe-core 4.14.1 interface subset glance implements so far).
import { isContextSpec } from '../collector/context.js';
import { Config, type EffectiveRule } from './config.js';
import { configure } from './configure.js';
import type { Engine } from './core-types.js';
import { AXE_VERSION } from './meta.js';
import { normalizeRunOptions, type RunOptions } from './options.js';
import type { ReporterFn } from './reporter-types.js';
import { Reporters } from './reporters.js';
import { run, type RunState } from './run.js';
import { getElementSource } from './source.js';

export interface AxeDeps {
  /** The window to test; `null` outside a browser (Node), where `run` rejects. */
  win: Window | null;
  loadEngine: () => Promise<Engine>;
  log: (line: string) => void;
}

function ruleInfo(config: Config, r: EffectiveRule): Record<string, unknown> {
  const out: Record<string, unknown> = {
    ruleId: r.id, description: r.description, help: r.help, helpUrl: config.helpUrl(r), tags: [...r.tags],
  };
  if (r.entry.actIds.length > 0) out.actIds = [...r.entry.actIds];
  out.enabled = r.enabled;
  return out;
}

export function createAxe(deps: AxeDeps) {
  const config = new Config();
  const reporters = new Reporters();
  const state: RunState = { running: false };
  const ids = (): Set<string> => new Set(config.effectiveRules().map((r) => r.id));
  return {
    version: AXE_VERSION,
    run(...args: unknown[]): Promise<unknown> | undefined {
      const win = deps.win;
      if (win === null) return Promise.reject(new Error('glance.run needs a page: inject glance.source into it'));
      return run({ win, config, reporters, loadEngine: deps.loadEngine, log: deps.log }, state, args);
    },
    configure(spec: unknown): void {
      configure(config, spec);
    },
    reset(): void {
      config.reset();
    },
    getRules(tags?: string[]): Record<string, unknown>[] {
      const all = config.effectiveRules();
      const wanted = tags === undefined || tags.length === 0 ? all : all.filter((r) => r.tags.some((t) => tags.includes(t)));
      return wanted.map((r) => ruleInfo(config, r));
    },
    addReporter(name: string, fn: ReporterFn, isDefault?: boolean): void {
      reporters.add(name, fn);
      if (isDefault === true) config.reporter = name;
    },
    hasReporter(name: string): boolean {
      return reporters.has(name);
    },
    getReporter(name: string): ReporterFn {
      return reporters.fn(reporters.resolve(name, config.reporter));
    },
    utils: {
      getElementSource,
      isContextSpec,
      normalizeRunOptions: (o: RunOptions): RunOptions => normalizeRunOptions(o, ids()),
    },
  };
}

export type Axe = ReturnType<typeof createAxe>;
