// Which file answers a request a fixture page makes (docs/spec/integration-fixtures.md §3: one
// static origin; the engine served wherever a page expects the reference bundle). Pure.
//
// The first CI run's 404 log showed two kinds of request the repository-root layout cannot
// answer: frame helper pages requested as /integration/rules/<rule>/frames/<page>.html (rooted
// at test/, not at the repository root), and the bundle requested as /axe.js. Which root the
// reference's own harness serves is a spec gap (docs/design/04-proof.md 4.3); answering from
// the repository root first and test/ second serves both layouts and changes no path that
// already resolved.

/** The path a page loads the reference's bundle from; answered with the engine under test. */
export const ENGINE_PATH = '/axe.js';

/** Paths under the fetched repository root that may answer `pathname`, in order. */
export function treePaths(pathname) {
  return pathname.startsWith('/test/') ? [pathname] : [pathname, `/test${pathname}`];
}
