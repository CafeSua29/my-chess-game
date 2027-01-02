import { resolve } from 'node:path';
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

// The page of the apps for phones (src/mobile): capacitor.config.json takes it from out/mobile.
export default defineConfig({
  root: resolve(__dirname, 'src/mobile'),
  plugins: [react()],
  build: {
    outDir: resolve(__dirname, 'out/mobile'),
    emptyOutDir: true,
    rollupOptions: {
      input: { index: resolve(__dirname, 'src/mobile/index.html'), net: resolve(__dirname, 'src/mobile/net.html') },
    },
  },
});
