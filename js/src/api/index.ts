// The public API object: the axe-core 4.14.1 interface (docs/COMPAT.md lists every member).
import { FrameComms } from '../frames/comms.js';
import type { Messenger } from '../frames/messenger.js';
import { makeCommons } from '../commons/index.js';
import { makeUtils } from '../utils/index.js';
import { TreeState } from '../utils/tree-state.js';
import { Config, type EffectiveRule } from './config.js';
import { configure } from './configure.js';
import type { Engine } from './core-types.js';
import { ExternalApis } from './external-apis.js';
import { AXE_VERSION } from './meta.js';
import { answerFrames, finishRun, runPartial } from './partial.js';
import type { Runtime } from './pipeline.js';
import { Plugins } from './plugins.js';
import type { ReporterFn } from './reporter-types.js';
import { Reporters } from './reporters.js';
import { run, type RunState } from './run.js';

export interface AxeDeps {
  /** The window to test; `null` outside a browser (Node), where running rejects. */
  win: Window | null;
  engine: () => Engine;
  log: (line: string) => void;
}

const NEEDS_PAGE = 'glance.run needs a page: inject glance.source into it';

function ruleInfo(config: Config, r: EffectiveRule): Record<string, unknown> {
  const out: Record<string, unknown> = { ruleId: r.id };
  if (r.description !== undefined) out.description = r.description;
  if (r.help !== undefined) out.help = r.help;
  out.helpUrl = config.helpUrl(r);
  out.tags = [...r.tags];
  if (r.actIds.length > 0) out.actIds = [...r.actIds];
  out.enabled = r.enabled;
  return out;
}

export function createAxe(deps: AxeDeps) {
  const config = new Config();
  const reporters = new Reporters(() => config.summaryHeaders());
  const state: RunState = { running: false };
  const win = (): Window => {
    if (deps.win === null) throw new Error(NEEDS_PAGE);
    return deps.win;
  };
  const external = new ExternalApis();
  const tree = new TreeState(win, () => external.internals);
  const comms = deps.win === null ? null : new FrameComms(deps.win, () => config.allowedOrigins);
  const rt = (): Runtime => {
    if (comms === null) throw new Error(NEEDS_PAGE);
    return { win: win(), config, reporters, engine: deps.engine, log: deps.log, comms, external };
  };
  if (deps.win !== null) answerFrames(rt(), state);
  const frames = (): Window[] => Array.from(win().document.querySelectorAll('iframe, frame'))
    .flatMap((f) => { const w = (f as HTMLIFrameElement).contentWindow; return w === null ? [] : [w]; });
  const plugins = comms === null ? null : new Plugins(comms, frames);
  const axe = {
    version: AXE_VERSION,
    get _tree(): unknown[] | undefined {
      return tree.current === null ? undefined : [tree.current.tree.root];
    },
    run(...args: unknown[]): Promise<unknown> | undefined {
      if (deps.win === null) return Promise.reject(new Error(NEEDS_PAGE));
      const out = run(rt(), state, args, () => tree.teardown());
      return out;
    },
    runPartial(context?: unknown, options?: unknown): Promise<unknown> {
      if (deps.win === null) return Promise.reject(new Error(NEEDS_PAGE));
      return runPartial(rt(), state, context, options).finally(() => tree.teardown());
    },
    finishRun(partials: unknown, options?: unknown): Promise<unknown> {
      if (deps.win === null) return Promise.reject(new Error(NEEDS_PAGE));
      return finishRun(rt(), partials, options);
    },
    configure(spec: unknown): void {
      configure(config, spec);
    },
    reset(): void {
      config.reset();
      comms?.installDefault();
    },
    resetLocale(): void {
      config.locale.reset();
    },
    getRules(tags?: string[]): Record<string, unknown>[] {
      const all = config.effectiveRules();
      const wanted = tags === undefined || tags.length === 0 ? all : all.filter((r) => r.tags.some((t) => tags.includes(t)));
      return wanted.map((r) => ruleInfo(config, r));
    },
    setup(node?: Node): unknown {
      return tree.setup(node);
    },
    teardown(): void {
      tree.teardown();
    },
    frameMessenger(m: Messenger): void {
      if (comms === null) throw new Error(NEEDS_PAGE);
      comms.install(m);
    },
    externalAPIs(spec: unknown): void {
      external.set(spec);
    },
    get plugins(): Record<string, unknown> {
      return plugins === null ? {} : plugins.plugins;
    },
    registerPlugin(plugin: Parameters<Plugins['register']>[0]): void {
      if (plugins === null) throw new Error(NEEDS_PAGE);
      plugins.register(plugin);
    },
    cleanup(resolve?: () => void, reject?: (e: unknown) => void): void {
      if (plugins === null) throw new Error(NEEDS_PAGE);
      plugins.cleanup().then(() => resolve?.(), (e: unknown) => reject?.(e));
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
    utils: makeUtils({ config, tree, engine: deps.engine, win, comms, internals: () => external.internals }),
    commons: makeCommons(tree, deps.engine),
  };
  return axe;
}

export type Axe = ReturnType<typeof createAxe>;
