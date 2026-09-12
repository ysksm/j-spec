import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// During `pnpm dev`, proxy /api to the Rust web-server (default port 8787).
export default defineConfig({
  plugins: [react()],
  server: {
    proxy: {
      "/api": {
        target: "http://127.0.0.1:8787",
        changeOrigin: true,
      },
    },
  },
  build: {
    outDir: "dist",
  },
});
