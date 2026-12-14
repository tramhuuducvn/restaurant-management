import { svelte } from '@sveltejs/vite-plugin-svelte'
import { defineConfig } from 'vitest/config'

// Must match the backend's PORT. 8081 is often taken on dev machines (e.g. Jenkins),
// so the default here follows the port the backend is actually running on.
const apiTarget = process.env.API_URL ?? 'http://localhost:8081'

export default defineConfig({
  plugins: [svelte()],
  server: {
    proxy: {
      '/api': apiTarget,
      '/healthz': apiTarget,
    },
  },
  build: {
    outDir: 'dist',
    sourcemap: false,
  },
  test: {
    environment: 'node',
    include: ['src/**/*.test.ts'],
  },
})
