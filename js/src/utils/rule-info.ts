// axe.utils.getRule (api-utils.md): the rule as configured. Built-in rules' selectors and
// filters are compiled into the core, so `selector` and `matches` are known only for rules
// added by configure().
import type { Config } from '../api/config.js';

export function getRule(config: Config, id: string): Record<string, unknown> {
  const r = config.effectiveRules().find((x) => x.id === id);
  if (r === undefined) throw new Error(`Cannot find rule by id: ${id}`);
  const lists = (g: string): string[] => r.checks.filter((c) => c.group === g).map((c) => c.id);
  return {
    id: r.id,
    selector: r.custom?.selector,
    excludeHidden: r.custom?.excludeHidden,
    enabled: r.enabled,
    pageLevel: r.pageLevel,
    reviewOnFail: r.reviewOnFail,
    impact: r.impact ?? undefined,
    tags: [...r.tags],
    actIds: [...r.actIds],
    any: lists('any'),
    all: lists('all'),
    none: lists('none'),
    matches: r.custom?.matches ?? undefined,
    metadata: { description: r.description, help: r.help, helpUrl: config.helpUrl(r) },
  };
}
