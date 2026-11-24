import { defineConfig } from 'vite'

// The gate page. `bun run dev` runs this on :5173 and the Hono server on :8787 behind it.
export default defineConfig({
  root: 'web',
  build: { outDir: '../dist/web', emptyOutDir: true },
  server: {
    port: 5173,
    proxy: {
      '/api': 'http://localhost:8787',
      '/play': 'http://localhost:8787',
      '/dev': 'http://localhost:8787',
    },
  },
})
