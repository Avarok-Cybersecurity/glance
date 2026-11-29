// Shapes shared by the reporters (api-reporters.md).

export type SelectorPath = string | string[];

/** A serialised element (DqElement.toJSON). */
export interface NodeSpec {
  selector: SelectorPath[];
  source: string | null;
  xpath: string[];
  ancestry: SelectorPath[];
  nodeIndexes: number[];
  fromFrame: boolean;
  /** With elementRef: the live element; `null` on finishRun's top-window nodes. */
  element?: Element | null;
}

export interface RawCheck {
  id: string;
  data: unknown;
  /** Absent when neither the rule nor the check has an impact. */
  impact?: string;
  message: string;
  relatedNodes: NodeSpec[];
}

export interface RawNode {
  any: RawCheck[];
  all: RawCheck[];
  none: RawCheck[];
  impact: string | null;
  result: 'passed' | 'failed' | 'cantTell';
  node: NodeSpec;
}

export interface RuleError {
  message: string;
  stack: string;
  name: string;
  ruleId: string;
  method: string;
}

export interface RawRule {
  id: string;
  result: 'passed' | 'failed' | 'cantTell' | 'inapplicable';
  pageLevel: boolean;
  impact: string | null;
  tags: readonly string[];
  description: string | undefined;
  help: string | undefined;
  helpUrl: string;
  error?: RuleError;
  inapplicable: never[];
  passes: RawNode[];
  incomplete: RawNode[];
  violations: RawNode[];
}

/** What every reporter needs besides the raw results. */
export interface Environment {
  testEngine: { name: string; version: string };
  testRunner: { name: string };
  testEnvironment: Record<string, unknown>;
  timestamp: string;
  url: string;
}

export type ReporterOptions = Record<string, unknown>;
export type ReporterFn = (
  raw: RawRule[],
  options: ReporterOptions,
  resolve: (value: unknown) => void,
  reject: (err: unknown) => void,
) => void;
