import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  // La política de contenido de la ventana no admite `data:`.
  build: { assetsInlineLimit: 0 },
  test: { environment: "jsdom", setupFiles: ["src/pruebas/preparar.ts"] },
});
