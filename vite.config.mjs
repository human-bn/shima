import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [react()],
  build: { target: "safari17", cssTarget: "safari17", modulePreload: false },
});
