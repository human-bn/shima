import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";
import { mathquill } from "./tools/mathquill.mjs";

export default defineConfig({
  plugins: [react(), mathquill()],
  build: { target: "safari17", cssTarget: "safari17", modulePreload: false },
});
