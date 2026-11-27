import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [sveltekit()],

  // Tauri expects a fixed port
  server: {
    host: '127.0.0.1',
    port: 1420,
    strictPort: true,
    watch: {
      ignored: ['**/src-tauri/**']
    }
  },

  // Clear the screen in dev mode
  clearScreen: false,

  // Env prefix for Tauri
  envPrefix: ['VITE_', 'TAURI_']
});
