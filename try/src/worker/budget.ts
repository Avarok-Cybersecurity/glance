// One Durable Object instance ("global") holds the browser budget (budget-logic.ts). A crossed
// alert threshold is logged once per month as one JSON line with "event":"try-now-budget", which
// a Workers Observability alert can match (docs/design/11-try-now.md, "Cost guard").
import { DurableObject } from 'cloudflare:workers';
import { begin, emptyBudget, end, withinBudget, type BeginResult, type BudgetState } from './budget-logic.js';
import type { Env } from './env.js';

const KEY = 'state';

export class BrowserBudget extends DurableObject<Env> {
  private async load(): Promise<BudgetState> {
    return (await this.ctx.storage.get<BudgetState>(KEY)) ?? emptyBudget(Date.now());
  }

  async begin(leaseId: string, limitSeconds: number): Promise<BeginResult> {
    const next = begin(await this.load(), Date.now(), limitSeconds, leaseId);
    await this.ctx.storage.put(KEY, next.state);
    return next.result;
  }

  async withinBudget(limitSeconds: number): Promise<boolean> {
    return withinBudget(await this.load(), Date.now(), limitSeconds);
  }

  async end(leaseId: string, seconds: number, limitSeconds: number): Promise<void> {
    const next = end(await this.load(), Date.now(), limitSeconds, leaseId, seconds);
    await this.ctx.storage.put(KEY, next.state);
    for (const a of next.alerts) {
      const line = JSON.stringify({ event: 'try-now-budget', level: a.fraction >= 1 ? 'error' : 'warn', ...a });
      if (a.fraction >= 1) console.error(line);
      else console.warn(line);
    }
  }
}

export function budgetStub(env: Env): DurableObjectStub<BrowserBudget> {
  return env.BUDGET.get(env.BUDGET.idFromName('global'));
}
