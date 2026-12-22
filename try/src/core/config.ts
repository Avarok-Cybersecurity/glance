// Every cap, weight and lifetime of Try now, in one place (docs/design/11-try-now.md). The Worker
// and the page's client both import this module, so a limit is stated once and enforced on both
// sides. Deployment values that differ per environment (the monthly browser budget, the expected
// Turnstile hostname) are wrangler vars instead, parsed and required by src/worker/env.ts.

export type Impact = 'critical' | 'serious' | 'moderate' | 'minor';

export const TRY = Object.freeze({
  /** Score weight of one node per impact (src/core/score.ts). */
  weights: Object.freeze({ critical: 10, serious: 5, moderate: 2, minor: 1 } satisfies Record<Impact, number>),

  crawl: Object.freeze({
    /** Pages a crawl scans when the visitor does not change the number. */
    defaultPages: 25,
    /** The most pages one crawl may scan; the crawl token carries the visitor's cap, never above this. */
    maxPages: 100,
    /** Pages scanned at the same time by one crawl. */
    concurrency: 3,
    /** How long a crawl token is valid. */
    tokenSeconds: 30 * 60,
    /** The user agent token robots.txt groups are matched against (RFC 9309). */
    robotsAgent: 'GlanceTryNow',
    /** RFC 9309 2.5: a crawler parses at least the first 500 KiB. */
    robotsMaxBytes: 500 * 1024,
    /** Link targets whose path ends in one of these extensions are not pages and are not queued (src/core/crawl.ts). */
    skipExtensions: Object.freeze([
      'pdf', 'zip', 'gz', 'tgz', 'bz2', 'xz', '7z', 'rar', 'tar', 'dmg', 'exe', 'msi', 'deb', 'rpm', 'apk', 'iso',
      'png', 'jpg', 'jpeg', 'gif', 'webp', 'avif', 'svg', 'ico', 'bmp', 'tif', 'tiff', 'heic',
      'mp3', 'wav', 'ogg', 'oga', 'flac', 'aac', 'm4a', 'opus',
      'mp4', 'm4v', 'webm', 'mov', 'avi', 'mkv', 'ogv',
      'woff', 'woff2', 'ttf', 'otf', 'eot',
      'css', 'js', 'mjs', 'map', 'json', 'xml', 'rss', 'atom', 'txt', 'csv', 'wasm',
      'doc', 'docx', 'xls', 'xlsx', 'ppt', 'pptx', 'odt', 'ods', 'odp', 'epub',
    ] as const),
  }),

  fetch: Object.freeze({
    /** Redirects followed for one request before it is refused. */
    maxRedirects: 5,
    /** Longest address accepted for a scan (src/core/guard.ts). */
    maxUrlLength: 2048,
    /** Per-request time cap for an origin fetch. */
    timeoutMs: 10_000,
    /** Size caps by kind of response. */
    maxHtmlBytes: 2 * 1024 * 1024,
    maxAssetBytes: 5 * 1024 * 1024,
    maxScriptBytes: 5 * 1024 * 1024,
  }),

  render: Object.freeze({
    /** Viewport of the cloud browser; the scan frame in the visitor's page has the same size. */
    viewport: Object.freeze({ width: 1280, height: 800 }),
    /** Navigation time cap in the cloud browser. */
    navigationMs: 15_000,
    /** Quiet time waited for after load, so pages that render with JavaScript settle. */
    settleMs: 1_500,
    /** Requests one render may make; the rest are aborted. */
    maxRequests: 200,
    /** Bytes one render may download in total. */
    maxTotalBytes: 25 * 1024 * 1024,
    /** Bytes of styles, images and fonts kept for the snapshot. */
    maxSnapshotBytes: 15 * 1024 * 1024,
    /** Thumbnail: the viewport screenshot, scaled to this width. */
    thumbnailWidth: 320,
    thumbnailQuality: 70,
  }),

  snapshot: Object.freeze({
    /** How long a rendered snapshot, its assets and thumbnail stay served (and the scan token is valid). */
    ttlSeconds: 30 * 60,
  }),

  budget: Object.freeze({
    /** Browser sessions open at the same time across the whole site. */
    maxConcurrentBrowsers: 6,
    /** A session lease not released within this time is counted as ended (a Worker that died mid-render). */
    leaseSeconds: 120,
    /** Fractions of the monthly budget at which one alert line is logged. */
    alertAt: Object.freeze([0.5, 0.8, 1]),
  }),

  /** Violated rules listed per page, highest score weight first (src/core/score.ts). */
  topRules: 3,

  /** Seconds a scan's result is awaited from the sandboxed frame before the page reports a timeout. */
  scanTimeoutMs: 60_000,

  /** Largest JSON body /try/api/* accepts. */
  maxRequestBytes: 8 * 1024,

  endpoints: Object.freeze({
    /** DNS over HTTPS (JSON API): every host is resolved here before anything is fetched from it. */
    doh: 'https://cloudflare-dns.com/dns-query',
    siteverify: 'https://challenges.cloudflare.com/turnstile/v0/siteverify',
    turnstileScript: 'https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit',
  }),

  /** Appended to the cloud browser's user agent and sent on every fetch, so site owners can tell Try now apart. */
  userAgent: 'GlanceTryNow/1.0 (+https://glance.avarok.net/docs/design/11-try-now/)',

  /** Paths on this site the scan frame loads: the engine and the runner (try/addon.mjs serves both). */
  /** The scripts each kind of snapshot frame gets: `scan` is Try now's (glance and its runner);
   *  `compare` is the live comparison's, whose runner (demo/remote/frame.mjs) loads each engine itself. */
  frameScripts: Object.freeze({
    scan: Object.freeze(['/demo/glance.min.js', '/try/runner.js']),
    compare: Object.freeze(['/try/compare-frame.js']),
  }),
});

/** Content types the scan frame may be served (the snapshot and its assets). */
export const SERVED_TYPES: readonly RegExp[] = Object.freeze([/^text\/html$/, /^text\/css$/, /^image\/[a-z0-9.+-]+$/, /^font\/[a-z0-9.+-]+$/]);
