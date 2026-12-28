import { defineConfig } from 'vite'
import { svelte } from '@sveltejs/vite-plugin-svelte'
export default defineConfig({ plugins: [svelte()], server: { port: 1427, strictPort: true }, build: { target: 'chrome120', assetsInlineLimit: 0, rollupOptions: { input: ['index.html', 'setup.html'] } }, clearScreen: false })
