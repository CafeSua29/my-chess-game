import { resolve } from 'node:path';
import react from '@vitejs/plugin-react';
import { defineConfig } from 'electron-vite';
import type { Plugin } from 'vite';

/**
 * The dev server injects an inline script for React fast refresh, which the strict CSP in
 * index.html would block. Only the served (dev) page is relaxed; the built page keeps the strict policy.
 */
function devContentSecurityPolicy(): Plugin {
  return {
    name: 'fog-chess:dev-csp',
    apply: 'serve',
    transformIndexHtml(html) {
      return html.replace("script-src 'self'", "script-src 'self' 'unsafe-inline'");
    },
  };
}

// Two pages, each with its own preload: the game window (index) and the hidden network window
// (net, roadmap 07). package.json has no "type": "module", so main and preload are built as
// CommonJS, which a sandboxed preload requires.
export default defineConfig({
  main: {},
  preload: {
    build: {
      // A sandboxed preload cannot load other files: each one is built whole, without shared chunks.
      isolatedEntries: true,
      rollupOptions: {
        input: { index: resolve(__dirname, 'src/preload/index.ts'), net: resolve(__dirname, 'src/preload/net.ts') },
      },
    },
  },
  renderer: {
    plugins: [react(), devContentSecurityPolicy()],
    build: {
      rollupOptions: {
        input: {
          index: resolve(__dirname, 'src/renderer/index.html'),
          net: resolve(__dirname, 'src/renderer/net.html'),
        },
      },
    },
  },
});
