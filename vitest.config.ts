import { defineConfig } from 'vitest/config';

export default defineConfig({
  define: { __GLANCE_VERSION__: JSON.stringify('test') },
  test: {
    include: ['js/test/**/*.test.ts', 'conformance/*.test.mjs', 'conformance/act/*.test.mjs', 'conformance/fast/*.test.mjs', 'bench/whole/*.test.mjs', 'conformance/fixtures/*.test.mjs', 'conformance/real-pages/*.test.mjs', 'scripts/lib/*.test.mjs', 'try/test/unit/**/*.test.ts'],
    pool: 'forks',
    poolOptions: { forks: { maxForks: 4, minForks: 1 } },
  },
});
