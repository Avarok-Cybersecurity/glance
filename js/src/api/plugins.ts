// axe.registerPlugin, axe.plugins, axe.cleanup (api-reporters.md, plugins).
import type { FrameComms } from '../frames/comms.js';

type Fn = (...args: unknown[]) => unknown;
interface Instance { id: string; cleanup?: (done: () => void) => void; [action: string]: unknown }
interface PluginSpec { id: string; run: Fn; collect?: Fn; cleanup?: (done: () => void) => void; commands: { id: string; callback: Fn }[] }

export class Plugin {
  readonly _registry: Record<string, Instance> = {};
  readonly _run: Fn;
  readonly _collect: Fn | undefined;

  constructor(spec: PluginSpec) {
    this._run = spec.run;
    this._collect = spec.collect;
  }

  run(...args: unknown[]): unknown {
    return this._run.apply(this, args);
  }

  collect(...args: unknown[]): unknown {
    if (this._collect === undefined) throw new TypeError('glance: this plugin has no collect');
    return this._collect.apply(this, args);
  }

  add(instance: Instance): void {
    this._registry[instance.id] = instance;
  }

  async cleanupAll(): Promise<void> {
    for (const inst of Object.values(this._registry)) {
      const c = inst.cleanup;
      if (typeof c === 'function') await new Promise<void>((done) => c.call(inst, () => done()));
    }
  }
}

export const CLEANUP = 'axe.cleanup';

export class Plugins {
  readonly plugins: Record<string, Plugin> = {};

  constructor(private readonly comms: FrameComms, private readonly frames: () => Window[]) {
    comms.on(CLEANUP, (_m, respond) => {
      this.cleanup().then(() => respond({ done: true }), (e: unknown) => respond(e instanceof Error ? e : new Error(String(e))));
    });
  }

  register(spec: PluginSpec): void {
    for (const cmd of spec.commands) {
      this.comms.on(cmd.id, (message, respond) => { cmd.callback(message, respond); });
    }
    this.plugins[spec.id] = new Plugin(spec);
  }

  async cleanup(): Promise<void> {
    for (const p of Object.values(this.plugins)) await p.cleanupAll();
    for (const w of this.frames()) {
      const r = await this.comms.request(w, CLEANUP, null, 500);
      if (r instanceof Error) throw r;
    }
  }
}
