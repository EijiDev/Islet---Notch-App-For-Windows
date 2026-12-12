import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";
import { resolve } from "node:path";

const root = import.meta.dirname;

// Tauri expects a fixed dev-server port and relies on TAURI_DEV_HOST/
// TAURI_ENV_* env vars; clearScreen is disabled so Rust build errors
// printed by `cargo tauri dev` stay visible in the same terminal.
export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
  },
  envPrefix: ["VITE_", "TAURI_"],
  build: {
    // WebView2 on Windows 11 ships a Chromium new enough for es2021.
    target: "es2021",
    minify: !process.env.TAURI_ENV_DEBUG,
    sourcemap: !!process.env.TAURI_ENV_DEBUG,
    rollupOptions: {
      input: {
        island: resolve(root, "island.html"),
        settings: resolve(root, "settings.html"),
        ruler: resolve(root, "ruler.html"),
        onboarding: resolve(root, "onboarding.html"),
      },
    },
  },
});
