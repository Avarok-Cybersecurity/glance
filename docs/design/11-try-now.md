# 11. Try now: scoring any site in the browser

The home page has a "Try now" section. You type a URL. A cloud browser renders the page.
Your browser then runs glance on a copy of the rendered page and scores it. You can also
crawl up to 100 pages of the same site. This note covers how it works, what it refuses,
what it costs, how closely the copy matches the live page, and what stays out of reach.

The code is in `try/`: `src/core` is pure logic, `src/worker` is the Cloudflare Worker on
`/try/api/*`, and `src/web` is the page and the scan frame. All caps, weights and lifetimes
live in `try/src/core/config.ts`. The deployment config is `wrangler.jsonc`.

## 11.1 Flow

1. The section's inline script (about 300 bytes) loads `/try/app.js` the first time the form
   is used. Nothing else of Try now loads before then, so the landing page's Lighthouse
   scores do not change.
2. `POST /try/api/render {url}`: the Worker checks the URL (11.2), takes a lease on the
   monthly browser budget (11.4), and renders the page in Browser Run.
3. The Worker returns three things. The first is a sanitized snapshot of the rendered DOM:
   form state, adopted and constructed stylesheets, and open shadow roots are serialized, and
   every script is removed. The second is a webp screenshot at about 320 px. The third is
   the page's same-origin links. Snapshot and screenshot are kept for 30 minutes in a
   Durable Object of their own (`SnapshotStore`, SQLite, values in chunks under the 2 MB row
   limit, deleted by an alarm at the expiry), under HMAC tokens bound to the scan. A Durable
   Object, not the Cache API: a cache put is per data centre, need not be visible to the next
   request and may be evicted at any time, and in production a frame answered 410 right
   after its render.
4. The page loads the snapshot into an iframe with `sandbox="allow-scripts"` and no
   allow-same-origin, so the frame has an opaque origin. The frame's CSP is
   `default-src 'none'` with two nonce'd scripts: glance (`/demo/glance.min.js`, with the
   wasm inlined) and the runner (`/try/runner.js`). The runner waits for load and fonts,
   runs `axe.run(document)`, and posts the results to the parent. The parent accepts a
   message only from that frame's window.
5. The page scores the results (11.5) and fills the page's row in the table: thumbnail,
   score, violations by impact, top rules, and a link to the details.

**While it runs.** A row appears as soon as its page is queued (as many as the page cap still
allows), with a spinner and the word "Waiting" or "Scanning", and is filled in place when the
page is done, or marked "Not scanned: <reason>". A progress bar counts finished pages of the
pages listed. The table and each pending row are `aria-busy="true"` until they settle; the
spinners are `aria-hidden`, the words beside them are their text equivalent, and the status
line (a polite live region) is updated once per finished page, not per tick. With
`prefers-reduced-motion: reduce`, the spinners and the bar's stripes stand still and the
words stay.

**When it ends.** Finished or failed, the results scroll into view and focus moves to their
heading, which is described by the site score or by the reason the run stopped. With reduced
motion the jump is instant. A visitor who has scrolled the form out of view, focused something
outside it, typed in it again or pressed Cancel is left where they are.

An opaque origin cannot read cross-origin CSS, so stylesheets are inlined as `<style>`.
`@import` chains become `data:text/css` URLs, up to three levels deep. Fonts become `data:`
URLs, since a font load from an opaque origin would need CORS, which the Worker never sends.
Images are served from `/try/api/asset/<scan>/<n>`, and only to that scan's token.

## 11.2 No open proxy, no SSRF

- **URL shape** (`core/guard.ts`):
  - Only http and https, on default ports.
  - No credentials in the URL, and no URL longer than 2048 characters.
  - No IP literals, in any form: dotted, decimal, octal or hex. A host whose last label is
    numeric is refused.
  - `localhost`, single-label names, and names under `.localhost`, `.internal` (which covers
    `metadata.google.internal`), `.local`, `.localdomain`, `.home.arpa` and `.onion` are refused.
- **DNS** (`worker/doh.ts`): the host is resolved over DoH, asking for both A and AAAA.
  Every answer must be public (`core/ip.ts`). Refused ranges:
  - private, loopback, link-local, CGNAT;
  - unique-local, multicast, unspecified, documentation and benchmarking ranges;
  - IPv4-mapped, NAT64 and 6to4 addresses that embed a refused IPv4 address;
  - the metadata addresses 169.254.169.254 and fd00:ec2::254.
- **Every request the browser makes** goes through the Worker.
  - The browser is launched with `guardrails: { allowedDomains: [] }`, and request
    interception is on (`worker/intercept.ts`).
  - Each paused request is fetched by the Worker's guarded fetcher (`worker/fetcher.ts`),
    which re-runs the URL and DNS checks, and the answer is passed back to the browser.
    `data:` and `blob:` URLs stay local.
  - Media, websockets, frames inside the page, beacons and non-GET requests are aborted.
  - There is a cap of 200 requests and 25 MiB per render.
- **Redirects** are always handled with `redirect: 'manual'`. Each hop is re-checked
  (shape, then DNS) before it is fetched, up to 5 hops. A redirect the browser follows is a
  new paused request, so it passes through the same check.
- **Headers**:
  - Requests carry only `User-Agent` and `Accept`: no cookies, no auth.
  - Upstream `Set-Cookie` and other headers are never passed on. The Worker writes every
    response header itself.
  - No `Access-Control-Allow-Origin` is ever sent.
  - API responses are `no-store` and `Cross-Origin-Resource-Policy: same-origin`.
- **Size, time and type caps**:
  - Pages: 2 MiB of HTML.
  - Assets: 5 MiB each, and the snapshot is capped at 15 MiB.
  - Timeouts: 10 s per fetch, 15 s navigation, 1.5 s settle.
  - Content types are matched to the request kind. What reaches the user is HTML, CSS,
    `image/*` or `font/*`.
- **Request checks** (`worker/http.ts`):
  - API POSTs must come from this site's `Origin`, carry `Content-Type: application/json`,
    and have `Sec-Fetch-Site: same-origin`.
  - Frame, thumbnail and asset GETs check `Sec-Fetch-Dest`.
  - Every snapshot URL needs its HMAC token, which expires after 30 minutes.
  - The frame and challenge pages send `frame-ancestors 'self'`.
- **Rate limits**: Workers Rate Limiting, per client address. Renders are limited to 40 a
  minute and crawl starts to 3 a minute.
- **Crawl**:
  - A crawl needs a Turnstile token, verified server-side with siteverify and checked
    against the expected hostname.
  - The site's robots.txt is fetched through the same guard and honoured for every page,
    the start page included.
  - The Worker keeps the crawl's own ledger in a Durable Object: its origin, robots rules,
    page cap and count. The cap is enforced there whatever the client claims.
  - The default is 25 pages and the hard maximum is 100. Pages are crawled breadth first,
    three at a time, and the crawl can be cancelled.

**Residual DNS-rebinding window.** The Worker resolves the name and then fetches it, and the
fetch resolves the name again. A name with a very short TTL could answer a public address to
the check and a private one to the fetch. This does not reach a private network here.
Workers subrequests and Browser Run egress leave from Cloudflare's network: they cannot
reach RFC 1918, loopback or link-local addresses of the owner's or anyone else's network,
and a private address resolved by Cloudflare's edge has nothing behind it. The guard is
defence in depth. It also stops the service from being used against public hosts that
trust the requester's address.

## 11.3 Why the page is rendered in a cloud browser

Most sites build part of their page with JavaScript. A scan of the server's HTML misses
whatever scripts add, and many single-page apps would score an empty shell. Browser Run
executes the site's scripts in Cloudflare's browser, behind the guards above. Your browser
never runs them: the snapshot's scripts and inline handlers are removed, and the frame
allows only the two nonce'd scripts.

The frame's `style-src 'unsafe-inline'` lets the site's own styles apply. They cannot run
code, and the frame has no network access beyond `img-src 'self' data:`.

## 11.4 Cost guard

Browser Run on Workers Paid includes 10 browser-hours a month, then costs $0.09 an hour.
Concurrency is billed on the monthly average of daily peaks above 10 browsers, at $2 for
each extra browser.

- The `BrowserBudget` Durable Object (`worker/budget.ts`, logic in `budget-logic.ts`)
  counts browser seconds per calendar month, in UTC.
- Each render takes a lease before launching and returns it with the seconds used,
  rounded up.
- A lease that is never returned, for example if the Worker was evicted, is charged its
  full 120 s.
- At or above `BROWSER_SECONDS_MONTHLY_LIMIT` (wrangler.jsonc vars, required, no default),
  the free limit is reached: the Durable Object refuses every new browser session, and a new
  crawl is refused before its bot check or robots.txt fetch (`withinBudget`). Both answer 503
  `{"error":"free-limit"}` with a message naming the reset, the first instant of the next
  calendar month UTC (`periodEnd`, derived from the same `monthOf` that counts the month), and
  a `Retry-After` counting down to it (`worker/limit.ts`).
- Browser Run's own refusal to start a session (HTTP 429, a quota or time limit) is the free
  limit too, with no known reset: "try again later".
- The page recognises `free-limit`: a crawl in progress starts no further page, keeps every
  finished row, marks the pending ones "Not scanned: free limit reached", and shows the
  message. The page only reports; the Worker decides.
- With six browsers already open, renders answer 503 "busy, try again in a minute".
- The configured limit is 28,800 s (8 h), below the included 10 h. At most 6 browsers run
  at once, below the 10 that concurrency billing allows for free.

**Alerts.** At 50 %, 80 % and 100 % of the limit, the Worker logs one line a month for
each threshold:

```json
{"event":"try-now-budget","level":"warn","fraction":0.8,"month":"2026-12","usedSeconds":23040,"limitSeconds":28800}
```

The level is `error` at 100 %. Observability is on in `wrangler.jsonc`. To be notified,
query `event = "try-now-budget"` in Workers Observability. For mail or chat delivery,
attach a Tail Worker (`tail_consumers`) that forwards matching lines to a webhook.

**Cost per page.** Rendering the fixture pages took 0.94 to 1.22 s of wall time per page,
browser launch included, measured with a local Chrome under `wrangler dev`. A Browser Run
session adds launch and network time: estimate 2 to 5 browser-seconds a page, charged as
whole seconds. The 28,800 s limit therefore covers roughly 5,800 to 14,000 pages a month
within the included hours. Beyond the included hours, a page costs about $0.0001 at 4 s.

## 11.5 Score

`score = round(100 × (1 − W_fail / W_total))`. W_total is the weight of every node checked,
counting violations, passes and incomplete results. W_fail is the weight of the nodes that
failed. Each node takes the weight of its impact: critical 10, serious 5, moderate 2,
minor 1.

A page with any violation scores at most 99. A page with no nodes has no score. The site
score is the mean of the page scores.

The score is a summary for comparing pages, not a compliance verdict. Automated checks find
only part of what WCAG asks, and the page says so. The code is in `core/score.ts`, with
unit tests.

## 11.6 Fidelity: snapshot scan against live scan

`try/test/e2e/fidelity.test.mjs` scans every fixture page two ways. One is the Try now
path: render, snapshot, and glance in the sandboxed frame. The other is glance injected
into the live page with its scripts running. The test requires every rule's violation,
pass and incomplete node counts to be equal.

`fixtures/shop/fidelity.html` holds the cases a copy could plausibly get wrong:

- contrast over a background image and under opacity;
- text in a pseudo-element;
- a link styled like the text, next to an underlined one;
- small and spaced targets;
- a sticky header;
- a value set by script;
- open and closed shadow roots;
- content added after load.

On the seven pages, all 77 rule-and-page pairs agree, including color-contrast,
link-in-text-block, button-name, image-alt and label. Two negative controls make the test
fail. One leaves out the stylesheet inlining: contrast changes. The other leaves out the
settle wait: the late content is missing. So running glance inside the Browser Run session
is not needed for accuracy on these cases.

Limits that remain:

- Content that loads only on scroll or interaction is not in the snapshot. Lazy images
  below the fold are captured if the browser fetched them.
- `<canvas>` pixels, video frames and the contents of iframes inside the page are not
  copied. Inner frames are aborted.
- Closed shadow roots are invisible to the serializer. They are invisible to a live scan
  too.
- Sites that block datacentre browsers, or that need a login, render as the block page or
  the login page.

## 11.7 Owner configuration

- **Browser Run**: the `browser` binding in `wrangler.jsonc`.
- **Turnstile**:
  - Create a widget for `glance.avarok.net`.
  - Set the repository variable `TURNSTILE_SITE_KEY` and the secret `TURNSTILE_SECRET_KEY`.
  - Until both exist, crawling answers 503 with a visible message, and single-page scans
    still work.
  - Cloudflare's test keys appear only in the test harness.
- **Token key**: generated in CI on every deploy (`openssl rand -hex 32`) and set with
  `wrangler secret bulk`.
- **Durable Objects**: `BrowserBudget` and `CrawlLedger` (SQLite-backed, migration tag
  `try-now-v1`), `SnapshotStore` (migration tag `try-now-v2`).
- **Rate limits**: namespaces 47101 and 47102.
