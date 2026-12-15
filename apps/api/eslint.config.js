import js from "@eslint/js";
import tseslint from "typescript-eslint";

export default tseslint.config(
  { ignores: ["dist", "coverage"] },
  {
    extends: [js.configs.recommended, ...tseslint.configs.recommendedTypeChecked],
    files: ["**/*.ts"],
    languageOptions: {
      parserOptions: {
        // Config files like vitest.config.ts and this file itself aren't
        // under tsconfig.json's rootDir (src/), so they fall back to the
        // lint-only project below instead of being unlintable.
        projectService: {
          defaultProject: "./tsconfig.eslint.json",
          allowDefaultProject: ["vitest.config.ts", "eslint.config.js"],
        },
        tsconfigRootDir: import.meta.dirname,
      },
    },
    rules: {
      // An unhandled promise in a request handler hangs the request instead
      // of returning an error, so this is a correctness rule here, not style.
      "@typescript-eslint/no-floating-promises": "error",
      "@typescript-eslint/no-unused-vars": ["warn", { argsIgnorePattern: "^_" }],
    },
  },
);
