import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import path from 'node:path';
import { defineConfig } from 'vite';

const repoRoot = import.meta.dirname;
const studioRoot = path.resolve(repoRoot, 'tools/design-studio');

export default defineConfig(() => {
  return {
    root: studioRoot,
    plugins: [react(), tailwindcss()],
    build: {
      outDir: path.resolve(repoRoot, 'dist'),
      emptyOutDir: true,
    },
    resolve: {
      alias: {
        '@': studioRoot,
      },
    },
    server: {
      hmr: process.env.DISABLE_HMR !== 'true',
      watch: process.env.DISABLE_HMR === 'true' ? null : {},
    },
  };
});
