// The monthly browser budget and the site-wide cap on open browsers, as pure state transitions.
// budget.ts holds the state in one Durable Object, so every decision is made in one place, one
// request at a time.
import { TRY } from '../core/config.js';

export interface BudgetState {
  /** Calendar month (UTC) `used` counts, as YYYY-MM. */
  month: string;
  /** Browser seconds used this month. */
  used: number;
  /** Open browser sessions: lease id → start time (ms). */
  leases: Record<string, number>;
  /** Fractions of the budget already alerted this month. */
  alerted: number[];
}

export type BeginResult = { ok: true } | { ok: false; reason: 'budget' | 'busy' };

export function monthOf(nowMs: number): string {
  return new Date(nowMs).toISOString().slice(0, 7);
}

/** When the period `monthOf(nowMs)` names ends and the budget starts again: the next month's first instant, UTC. */
export function periodEnd(nowMs: number): number {
  const d = new Date(nowMs);
  return Date.UTC(d.getUTCFullYear(), d.getUTCMonth() + 1, 1);
}

/** Whether a new browser session may start as far as the monthly budget goes (`begin` decides for real). */
export function withinBudget(state: BudgetState, nowMs: number, limitSeconds: number): boolean {
  return current(state, nowMs).used < limitSeconds;
}

export function emptyBudget(nowMs: number): BudgetState {
  return { month: monthOf(nowMs), used: 0, leases: {}, alerted: [] };
}

/** A new month starts from zero; leases never released are charged their whole lease time. */
function current(state: BudgetState, nowMs: number): BudgetState {
  const s: BudgetState = state.month === monthOf(nowMs) ? { ...state, leases: { ...state.leases }, alerted: [...state.alerted] } : { ...emptyBudget(nowMs), leases: { ...state.leases } };
  for (const [id, started] of Object.entries(s.leases)) {
    if (started + TRY.budget.leaseSeconds * 1000 <= nowMs) {
      delete s.leases[id];
      s.used += TRY.budget.leaseSeconds;
    }
  }
  return s;
}

export function begin(state: BudgetState, nowMs: number, limitSeconds: number, leaseId: string): { state: BudgetState; result: BeginResult } {
  const s = current(state, nowMs);
  if (s.used >= limitSeconds) return { state: s, result: { ok: false, reason: 'budget' } };
  if (Object.keys(s.leases).length >= TRY.budget.maxConcurrentBrowsers) return { state: s, result: { ok: false, reason: 'busy' } };
  s.leases[leaseId] = nowMs;
  return { state: s, result: { ok: true } };
}

export interface Alert {
  fraction: number;
  month: string;
  usedSeconds: number;
  limitSeconds: number;
}

/** Releases a lease and charges its seconds (rounded up); returns the alert thresholds this crossed. */
export function end(state: BudgetState, nowMs: number, limitSeconds: number, leaseId: string, seconds: number): { state: BudgetState; alerts: Alert[] } {
  if (!(seconds >= 0)) throw new Error(`browser seconds must be non-negative, got ${seconds}`);
  const s = current(state, nowMs);
  // A lease that already expired was charged in current(); charging it again would count it twice.
  if (!Object.hasOwn(s.leases, leaseId)) return { state: s, alerts: [] };
  delete s.leases[leaseId];
  s.used += Math.ceil(seconds);
  const alerts: Alert[] = [];
  for (const fraction of TRY.budget.alertAt) {
    if (s.used >= fraction * limitSeconds && !s.alerted.includes(fraction)) {
      s.alerted.push(fraction);
      alerts.push({ fraction, month: s.month, usedSeconds: s.used, limitSeconds });
    }
  }
  return { state: s, alerts };
}
