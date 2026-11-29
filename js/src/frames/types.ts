// Partial results (api-frames.md): what one window's pass produces, JSON-serialisable, and what
// finishRun combines. The shape is glance's own; callers treat it as opaque.
import type { Impact } from '../generated/rules.js';
import type { Environment, NodeSpec } from '../api/reporter-types.js';

export type Outcome = 'passed' | 'failed' | 'cantTell';

export interface PartialCheck {
  id: string;
  data: unknown;
  /** The check's effective impact; `null` when neither the rule nor the check has one. */
  impact: Impact | null;
  relatedNodes: NodeSpec[];
  /** Only on evaluated nodes: the check's value (`null` = cannot tell). */
  result?: boolean | null;
}

/**
 * A node of a rule. A node the core already classified has `outcome`, `impact` and only its
 * listed checks; an evaluated node (checks run in JS, `frame-tested`) has every check with its
 * `result`, and is classified when the partial results are finished.
 */
export interface PartialNode {
  node: NodeSpec;
  outcome?: Outcome;
  impact?: Impact | null;
  any: PartialCheck[];
  all: PartialCheck[];
  none: PartialCheck[];
  /** `frame-tested` only: index of the frame in the window's `frames`. */
  frame?: number;
}

export interface PartialError {
  name: string;
  message: string;
  method: string;
  stack: string;
}

export interface PartialRule {
  id: string;
  pageLevel: boolean;
  reviewOnFail: boolean;
  error?: PartialError;
  nodes: PartialNode[];
}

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
