// The core's run options and results JSON (crates/glance-a11y/src/engine/options.rs and
// src/results.rs). Keep in step with those types; the Rust side rejects unknown fields.
import type { CheckGroup, Impact } from '../generated/rules.js';
import type { SelectorPath } from './reporter-types.js';

export interface CoreOptions {
  rules: { id: string; impact: Impact; reviewOnFail: boolean; raw: boolean }[];
  checks: Record<string, { enabled: boolean; options: unknown }>;
  page: boolean;
  initiator: boolean;
  /** Every frame hosting this document is in the focus order (true in the top window). */
  inFocusOrder: boolean;
  /** The frame hosting this document can show content (true in the top window). */
  hostShown: boolean;
  selectors: boolean;
  ancestry: boolean;
  xpath: boolean;
  absolutePaths: boolean;
  resultTypes: string[] | null;
  /** Fast mode (options-run.md `fast`): rules may make the trades docs/COMPAT-FAST.md lists. */
  fast: boolean;
}

export interface CoreRelated {
  node: number;
  target?: SelectorPath[];
  ancestry?: SelectorPath[];
  xpath?: string[];
}

export interface CoreCheck {
  id: string;
  impact: Impact;
  data: unknown;
  related: CoreRelated[];
}

export interface CoreNode extends CoreRelated {
  result: 'passed' | 'failed' | 'cantTell';
  impact: Impact | null;
  any: CoreCheck[];
  all: CoreCheck[];
  none: CoreCheck[];
}

/** A check's raw value on a node of a `raw` rule (`null` = cannot tell). */
export interface CoreEvaluatedCheck {
  id: string;
  group: CheckGroup;
  result: boolean | null;
  data: unknown;
  related: CoreRelated[];
}

export interface CoreEvaluated extends CoreRelated {
  checks: CoreEvaluatedCheck[];
}

export interface CoreRule {
  id: string;
  result: 'passed' | 'failed' | 'cantTell' | 'inapplicable';
  impact: Impact | null;
  pageLevel: boolean;
  error?: { name: string; message: string; method: string; node: number };
  passes: CoreNode[];
  incomplete: CoreNode[];
  violations: CoreNode[];
  /** `raw` rules only. */
  evaluated?: CoreEvaluated[];
}

export interface CoreOutput {
  rules: CoreRule[];
}

/** The compiled core (crates/glance-wasm): the rule run plus the bindings the API layer calls
 * outside it. Every call is synchronous; the module is instantiated once, on first use. */
export interface Engine {
  run(snapshot: Uint8Array, options: string, host: object): string;
  /** Packed request (frames/aggregate-request.ts) and JSON `resultTypes`; JSON out. */
  aggregate(request: Uint32Array, resultTypes: string): string;
  /** The packed request's check codes, as JSON. */
  aggregateCodes(): string;
  paths(snapshot: Uint8Array, flags: string, rows: Uint32Array): string;
  hidden(snapshot: Uint8Array, rows: Uint32Array, host: object): Uint8Array;
  hiddenForAt(snapshot: Uint8Array, rows: Uint32Array, host: object): Uint8Array;
  commonsImplicitRole(snapshot: Uint8Array, host: object, row: number): string | undefined;
  commonsAriaLabel(snapshot: Uint8Array, host: object, row: number): string | undefined;
  commonsRoleType(snapshot: Uint8Array, host: object, row: number): string | undefined;
  commonsIsFocusable(snapshot: Uint8Array, host: object, row: number): boolean;
  commonsIsNativelyFocusable(snapshot: Uint8Array, host: object, row: number): boolean;
  commonsIsVisible(snapshot: Uint8Array, host: object, row: number, screenReader: boolean): boolean;
  commonsAccessibleText(snapshot: Uint8Array, host: object, row: number, options: string): string;
  roleTypeOf(role: string): string | undefined;
  standards(): string;
}
