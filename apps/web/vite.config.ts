import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

export default defineConfig({
  plugins: [react()],
  define: {
    // Tamagui ships a browser build that reads process.env for optional
    // native/static flags. Vite has no Node process shim in the browser.
    "process.env": "{}",
  },
  server: {
    host: "127.0.0.1",
    port: 5173,
    proxy: {
      "/rpc": "http://127.0.0.1:8787",
      "/api": "http://127.0.0.1:8787",
      "/health": "http://127.0.0.1:8787",
    },
  },
  build: {
    outDir: "dist",
    emptyOutDir: true,
    rollupOptions: {
      output: {
        manualChunks(id: string) {
          if (id.includes("/tamagui/") || id.includes("@tamagui/")) {
            return "tamagui";
          }
        },
      },
    },
  },
});
