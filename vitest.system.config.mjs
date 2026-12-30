import { defineConfig } from "vitest/config";

export default defineConfig({
  test: { include: ["tests/system/**/*.test.mjs"], fileParallelism: false, expect: { poll: { timeout: 10000 } } },
});
