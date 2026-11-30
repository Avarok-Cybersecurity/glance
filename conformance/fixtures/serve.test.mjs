import { describe, expect, it } from 'vitest';
import { ENGINE_PATH, treePaths } from './serve.mjs';

describe('treePaths', () => {
  it('answers a repository-rooted path from the repository root only', () => {
    expect(treePaths('/test/integration/rules/x/x.html')).toEqual(['/test/integration/rules/x/x.html']);
  });
  it('answers a test/-rooted path from the repository root, then from test/', () => {
    expect(treePaths('/integration/rules/x/frames/a.html')).toEqual(['/integration/rules/x/frames/a.html', '/test/integration/rules/x/frames/a.html']);
  });
  it('names the bundle path the engine is served at', () => {
    expect(ENGINE_PATH).toBe('/axe.js');
  });
});
