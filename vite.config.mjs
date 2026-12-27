import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";
import { look } from "./tools/look.mjs";
import { mathquill } from "./tools/mathquill.mjs";

export default defineConfig({
  envPrefix: ["VITE_", "TAURI_ENV_"],
  plugins: [react(), look(), mathquill()],
  build: { target: "safari17", cssTarget: "safari17", modulePreload: false },
});
