import { defineConfig } from 'vitest/config';

export default defineConfig({
  test: {
    include: ['src/**/*.test.ts'],
    environment: 'node',
    // The on-disk module cache (on by default in Vitest 5) is shared between Vitest processes; the
    // suite takes about a second without it. (The "second copy of Vitest" failures once blamed on
    // it came from the drive letter case of the path to vitest.mjs: see scripts/lib/proc.mjs.)
    fsModuleCache: false,
  },
});
