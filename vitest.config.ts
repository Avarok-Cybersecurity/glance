import { defineConfig } from 'vitest/config';

export default defineConfig({
  define: { __GLANCE_VERSION__: JSON.stringify('test') },
  test: {
    include: ['js/test/**/*.test.ts', 'conformance/{act,fixtures}/*.test.mjs'],
    pool: 'forks',
    poolOptions: { forks: { maxForks: 4, minForks: 1 } },
  },
});
