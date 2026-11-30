// axe.externalAPIs (api-frames.md): data the engine cannot gather itself. Each window's pass
// waits for the element-internals promise before its walk; the collector reads the answer
// (collector/internals.ts): `role` and the ARIA properties.
import type { ElementInternalsEntry } from '../collector/internals.js';

type Getter = () => Promise<ElementInternalsEntry[]>;

export class ExternalApis {
  private getter: Getter | null = null;
  private timeout = 1000;
  /** The last answer, for the collector's internals reader; null when none was supplied. */
  internals: ElementInternalsEntry[] | null = null;

  set(spec: unknown): void {
    const o = typeof spec === 'object' && spec !== null ? (spec as Record<string, unknown>) : {};
    this.getter = typeof o.getElementInternals === 'function' ? (o.getElementInternals as Getter) : null;
    this.timeout = typeof o.elementInternalsTimeout === 'number' ? o.elementInternalsTimeout : 1000;
    this.internals = null;
  }

  async load(): Promise<void> {
    const getter = this.getter;
    if (getter === null) return;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const timeout = new Promise<never>((_, reject) => {
      timer = setTimeout(() => reject(new Error('Timeout called for elementInternals')), this.timeout);
    });
    try {
      this.internals = await Promise.race([getter(), timeout]);
    } finally {
      clearTimeout(timer);
    }
  }
}
