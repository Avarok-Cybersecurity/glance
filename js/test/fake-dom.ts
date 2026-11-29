// A minimal stand-in for the document in API tests that never reach the DOM walk. Justified
// mock: the argument and context-validation paths read only `querySelectorAll` and identity;
// the real DOM path is covered by the differential suite in Chromium.
export function fakeDocument(): Document {
  return { nodeType: 9, querySelectorAll: () => [] } as unknown as Document;
}

export function fakeWindow(): Window {
  return { document: fakeDocument() } as unknown as Window;
}
