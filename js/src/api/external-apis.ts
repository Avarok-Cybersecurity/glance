// axe.externalAPIs (api-frames.md): data the engine cannot gather itself. `run` waits for the
// element-internals promise before testing; only `internals.role` matters in 4.14.1.

export interface ElementInternalsEntry { ancestry: unknown; internals: { role?: string; [prop: string]: unknown } }
type Getter = () => Promise<ElementInternalsEntry[]>;

export class ExternalApis {
  private getter: Getter | null = null;
  private timeout = 1000;
  /** The last answer, for the facts that read custom-element internals. */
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
