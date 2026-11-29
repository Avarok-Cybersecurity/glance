// Partial results (api-frames.md): what one window's pass produces, JSON-serialisable, and what
// finishRun combines, in the shape api-frames.md gives.
import type { Environment, NodeSpec } from '../api/reporter-types.js';

export type Outcome = 'passed' | 'failed' | 'cantTell';

/** One check's value on one node (`result` absent = cannot tell); no message, no impact. */
export interface PartialCheck {
  id: string;
  data: unknown;
  result?: boolean;
  relatedNodes: NodeSpec[];
}

/** A node a rule applies to, with every check the rule ran on it; classified at finish. */
export interface PartialNode {
  any: PartialCheck[];
  all: PartialCheck[];
  none: PartialCheck[];
  node: NodeSpec;
}

export interface PartialError {
  name: string;
  message: string;
  method: string;
  stack: string;
}

/** api-frames.md: before finishRun every rule is `inapplicable` with impact `null`. */
export interface PartialRule {
  id: string;
  result: 'inapplicable';
  pageLevel: boolean;
  impact: null;
  nodes: PartialNode[];
  error?: PartialError;
}

/** A node on which every check of the rule is disabled is not one the rule applies to. */
export const partialRule = (id: string, pageLevel: boolean, nodes: PartialNode[]): PartialRule => ({
  id, result: 'inapplicable', pageLevel, impact: null,
  nodes: nodes.filter((n) => n.any.length + n.all.length + n.none.length > 0),
});

export interface PartialResult {
  results: PartialRule[];
  /** Every in-context frame of the window whose content is to be tested, in document order. */
  frames: NodeSpec[];
  environmentData: Environment;
}

/** The part of a context that applies inside one frame (api-frames.md, getFrameContexts). */
export interface FrameContext {
  include: unknown[];
  exclude: unknown[];
  initiator: false;
  focusable: boolean;
  size: { width: number; height: number };
  page: boolean;
}
