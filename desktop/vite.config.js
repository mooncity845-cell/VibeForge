import { defineConfig } from "vite";
export default defineConfig({
  server: { port: 1420, strictPort: true },
  clearScreen: false,
  optimizeDeps: { esbuildOptions: { target: "esnext" } },
  build: { target: "es2022", minify: "esbuild", sourcemap: false },
});
