import { defineConfig } from "vite";
import solid from "vite-plugin-solid";

export default defineConfig({
  plugins: [solid()],
  clearScreen: false,
  // Without this, a PostCSS file in any folder above would be used.
  css: { postcss: {} },
  server: { port: 1430, strictPort: true },
  build: { target: "safari16" },
});
