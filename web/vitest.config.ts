import { defineConfig } from 'vitest/config'

// Unit tests only (src/**/*.test.ts); browser tests live in e2e/ (Playwright).
export default defineConfig({
  test: {
    include: ['src/**/*.test.ts'],
    // `make coverage`: the client's logic. Screens (.tsx) are the browser
    // tests' part, which this does not see.
    coverage: {
      provider: 'v8',
      include: ['src/**/*.ts'],
      exclude: ['src/protocol/generated/**', 'src/**/*.test.ts'],
      reporter: ['text-summary', 'html'],
      reportsDirectory: 'coverage',
    },
  },
})
