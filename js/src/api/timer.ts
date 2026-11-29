// performanceTimer: glance's own phases (collect, evaluate, report) with their durations.

export class PhaseTimer {
  private readonly start = performance.now();

  constructor(private readonly on: boolean, private readonly log: (line: string) => void) {}

  private line(name: string, ms: number): void {
    if (this.on) this.log(`glance ${name}: ${ms.toFixed(2)}ms`);
  }

  phase<T>(name: string, f: () => T): T {
    const t = performance.now();
    const v = f();
    this.line(name, performance.now() - t);
    return v;
  }

  async phaseAsync<T>(name: string, f: () => Promise<T>): Promise<T> {
    const t = performance.now();
    const v = await f();
    this.line(name, performance.now() - t);
    return v;
  }

  total(): void {
    this.line('total', performance.now() - this.start);
  }
}
