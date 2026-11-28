import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import path from 'path';
import tauri from '@tauri-apps/cli/vite';

export default defineConfig({
  plugins: [react(), tauri.vitePlugin()],
  resolve: {
    alias: {
      '@': path.resolve(__dirname, './src'),
    },
  },
  server: {
    port: 5174,
  },
});
