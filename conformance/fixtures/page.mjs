// The page a fixture runs in (docs/spec/integration-fixtures.md §3): the fragment inside a
// container in the body of a complete top-level document, served from the fixture's own
// directory so relative iframe sources resolve against the fetched tree. Pure.
//
// Calibration against the reference (docs/design/04-proof.md 4.3) settled two choices §3
// leaves open, each from the targets the reference's results were compared on:
// - the container is `#fixture`: a fixture expects a node of that id in its results;
// - the run's context is that container, not the document: a fixture that judges every element
//   expects `#fixture` and never `html`, `head` or `body`.
// The engine is injected after load (inpage.mjs); loading it in the head instead, a viewport of
// 800x600 and a 1.5 s wait before the run changed no fixture's outcome for the reference.

export const ORIGIN = 'http://localhost:9876';

/** The id of the element that holds the fragment. */
export const CONTAINER_ID = 'fixture';

/** The context every fixture runs on. */
export const RUN_CONTEXT = `#${CONTAINER_ID}`;

/** A complete document holding `fragment` in the container. */
export function wrapperHtml(fragment) {
  return [
    '<!doctype html>',
    '<html lang="en"><head><meta charset="utf-8"><title>glance fixture</title></head>',
    `<body><div id="${CONTAINER_ID}">${fragment}</div></body></html>`,
  ].join('\n');
}

/** The URL the wrapper is served at, beside the fixture's own files. */
export function wrapperUrl(relDir, name) {
  return `${ORIGIN}/${relDir}/${name}.glance-runner.html`;
}
