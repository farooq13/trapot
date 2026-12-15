import { defineConfig } from "vitest/config";

export default defineConfig({
  test: {
    // Excludes the compiled test output in dist/ in addition to Vitest's
    // own defaults, so a stale build never causes tests to run twice.
    exclude: ["**/node_modules/**", "**/dist/**"],
  },
});
