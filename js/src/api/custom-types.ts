// Custom checks and rules as configure() stores them (api-configure.md, checks and rules).
import type { Impact, MessageTemplate } from '../generated/rules.js';
import type { VirtualNode } from '../utils/vnode.js';
import type { CheckRef } from './config.js';
import type { NodeSpec } from './reporter-types.js';

/** `this` inside a check's evaluate. */
export interface CheckContext {
  data(value: unknown): void;
  relatedNodes(nodes: unknown): void;
  async(): (result: unknown) => void;
}

/** What a check's `after` receives and returns: one entry per node the check ran on. */
export interface AfterResult {
  id: string;
  data: unknown;
  result: boolean | undefined;
  relatedNodes: NodeSpec[];
  /** The node the check ran on, serialised: `after` runs where partial results are finished. */
  node: NodeSpec;
}

export type EvaluateFn = (this: CheckContext, node: Element, options: unknown, virtualNode: VirtualNode) => unknown;
export type AfterFn = (results: AfterResult[], options: unknown) => unknown;
export type MatchesFn = (node: Element, virtualNode: VirtualNode) => unknown;

export interface CheckMessagesIn {
  pass?: MessageTemplate;
  fail?: MessageTemplate;
  incomplete?: MessageTemplate;
}

/** A configured check: a custom one, or the fields given to a built-in. */
export interface CustomCheck {
  id: string;
  evaluate?: EvaluateFn;
  after?: AfterFn;
  options?: unknown;
  enabled?: boolean;
  impact?: Impact;
  messages?: CheckMessagesIn;
}

/** A rule added by configure() (not in rules.json), with the spec's defaults applied. */
export interface CustomRule {
  id: string;
  selector: string;
  excludeHidden: boolean;
  enabled: boolean;
  pageLevel: boolean;
  checks: CheckRef[];
  /** Per-rule check options from `{ id, options }` list entries. */
  checkOptions: Map<string, unknown>;
  tags: string[];
  matches: MatchesFn | null;
  impact: Impact | null;
  reviewOnFail: boolean;
  actIds: string[];
  description: string | undefined;
  help: string | undefined;
  helpUrl: string | undefined;
}
