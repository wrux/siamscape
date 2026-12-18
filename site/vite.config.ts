import { defineConfig } from 'vite'

import { tanstackStart } from '@tanstack/react-start/plugin/vite'

import viteReact from '@vitejs/plugin-react'

// The game gateway serves this site on its own origin and proxies pages here. Hot reload
// connects straight to this dev server instead of through the gateway.
const sitePort = Number(process.env.SIAMSCAPE_SITE_PORT || 3000)

const config = defineConfig({
  resolve: { tsconfigPaths: true },
  server: { hmr: { clientPort: sitePort } },
  plugins: [tanstackStart(), viteReact()],
})

export default config
