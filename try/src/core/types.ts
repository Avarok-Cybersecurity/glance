// The JSON exchanged between the page's client, the Worker (/try/api/*) and the scan frame's
// runner. One definition, imported by all three.
import type { Impact } from './config.js';
import type { RobotsRules } from './robots.js';

/** The refusal code (ApiError.error) for "the free limit is reached": the monthly browser budget is used,
 *  or the cloud browser refused a new session for its own quota. The page stops the run on it. */
export const FREE_LIMIT = 'free-limit';

/** The kinds of snapshot frame (`mode` of /try/api/frame/:id): see TRY.frameScripts. */
export type FrameMode = 'scan' | 'compare';

/** POST /try/api/render */
export interface RenderRequest {
  url: string;
  /** Present when the page is part of a crawl: the crawl's id and token from POST /try/api/crawl. */
  crawl: CrawlTicket | null;
}

export interface CrawlTicket {
  id: string;
  token: string;
}

export interface RenderResponse {
  /** The address asked for, and where the cloud browser ended up after redirects. */
  requested: string;
  url: string;
  title: string;
  /** Same-origin links of the rendered page, absolute, fragment removed (crawl candidates). */
  links: string[];
  /** Paths on this site, each carrying the scan's token: the snapshot for the scan frame and the thumbnail. */
  frame: string;
  thumbnail: string;
  /** Unix seconds after which frame and thumbnail are no longer served. */
  expires: number;
}

/** POST /try/api/crawl */
export interface CrawlRequest {
  url: string;
  pages: number;
  turnstile: string;
}

export interface CrawlResponse {
  ticket: CrawlTicket;
  /** The origin every page of the crawl must be on, and the page cap the server enforces. */
  origin: string;
  pages: number;
  expires: number;
  /** Whether a robots.txt applied, as a sentence for the visitor, and its rules (the client skips
   *  disallowed pages before asking; the server refuses them either way). */
  robots: string;
  rules: RobotsRules;
}

/** GET /try/api/config: what the page may offer. */
export interface TryConfigResponse {
  crawl: { available: true } | { available: false; message: string };
}

/** Every refusal or failure of /try/api/*: a stable code and a sentence for the visitor. */
export interface ApiError {
  error: string;
  message: string;
}

/** One rule's outcome as the frame's runner reports it, trimmed from the axe results object. */
export interface RuleOutcome {
  id: string;
  impact: Impact | null;
  help: string;
  helpUrl: string;
  nodes: ReadonlyArray<{ impact: Impact | null }>;
}

export interface PageResults {
  violations: readonly RuleOutcome[];
  passes: readonly RuleOutcome[];
  incomplete: readonly RuleOutcome[];
}

/** posted by the scan frame's runner to its parent */
export type RunnerMessage =
  | { type: 'glance-try-result'; results: PageResults; elements: number }
  | { type: 'glance-try-error'; message: string };
