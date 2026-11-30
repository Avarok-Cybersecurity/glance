// The page a fixture runs in (docs/spec/integration-fixtures.md §3): the fragment inside a
// container in the body of a complete top-level document, served from the fixture's own
// directory so relative iframe sources resolve against the fetched tree. Pure.
//
// Calibration against the reference (docs/design/04-proof.md 4.3) settled three choices §3
// leaves open, each from the targets the reference's results were compared on:
// - the container is `#fixture`: fixtures expect a node of that id in their results;
// - the run's context is that container, not the document: fixtures that judge every element
//   expect `#fixture` and never `html`, `head` or `body`;
// - the engine loads from a script in the head, before the fragment parses, as a page that
//   ships the bundle loads it: injected after load, the reference misjudged elements whose
//   state the fragment's own scripts set while parsing.

import { ENGINE_PATH } from './serve.mjs';

export const ORIGIN = 'http://localhost:9876';

/** The id of the element that holds the fragment. */
export const CONTAINER_ID = 'fixture';

/** The context every fixture runs on. */
export const RUN_CONTEXT = `#${CONTAINER_ID}`;

/** A complete document that loads the engine, then holds `fragment` in the container. */
export function wrapperHtml(fragment) {
  return [
    '<!doctype html>',
    '<html lang="en"><head><meta charset="utf-8"><title>glance fixture</title>',
    `<script src="${ENGINE_PATH}"></script></head>`,
    `<body><div id="${CONTAINER_ID}">${fragment}</div></body></html>`,
  ].join('\n');
}

/** The URL the wrapper is served at, beside the fixture's own files. */
export function wrapperUrl(relDir, name) {
  return `${ORIGIN}/${relDir}/${name}.glance-runner.html`;
}
