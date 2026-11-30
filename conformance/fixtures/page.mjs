// The page a fixture runs in (docs/spec/integration-fixtures.md §3, recommended choices): the
// fragment inside a container in the body of a complete top-level document, served from the
// fixture's own directory so relative iframe sources resolve against the fetched tree. Pure.

export const ORIGIN = 'http://localhost:9876';

/** A complete document holding `fragment` in `#glance-fixture`. */
export function wrapperHtml(fragment) {
  return [
    '<!doctype html>',
    '<html lang="en"><head><meta charset="utf-8"><title>glance fixture</title></head>',
    `<body><div id="glance-fixture">${fragment}</div></body></html>`,
  ].join('\n');
}

/** The URL the wrapper is served at, beside the fixture's own files. */
export function wrapperUrl(relDir, name) {
  return `${ORIGIN}/${relDir}/${name}.glance-runner.html`;
}
