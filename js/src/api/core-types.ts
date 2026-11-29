// The core's run options and results JSON (crates/glance-a11y/src/engine/options.rs and
// src/results.rs). Keep in step with those types; the Rust side rejects unknown fields.
import type { Impact } from '../generated/rules.js';
import type { SelectorPath } from './reporter-types.js';

export interface CoreOptions {
  rules: { id: string; impact: Impact; reviewOnFail: boolean }[];
  checks: Record<string, { enabled: boolean; options: unknown }>;
  page: boolean;
  selectors: boolean;
  ancestry: boolean;
  xpath: boolean;
  absolutePaths: boolean;
  resultTypes: string[] | null;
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

export interface CoreRule {
  id: string;
  result: 'passed' | 'failed' | 'cantTell' | 'inapplicable';
  impact: Impact | null;
  pageLevel: boolean;
  error?: { name: string; message: string; method: string; node: number };
  passes: CoreNode[];
  incomplete: CoreNode[];
  violations: CoreNode[];
}

export interface CoreOutput {
  rules: CoreRule[];
}

/** The compiled core: `run(snapshot, optionsJson, host)` returns the results JSON. */
export interface Engine {
  run(snapshot: Uint8Array, options: string, host: object): string;
}
