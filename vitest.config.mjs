import { defineConfig } from "vitest/config";

export default defineConfig({
  test: { include: ["checks/**/*.test.mjs", "src/**/*.test.{ts,tsx}"] },
});
