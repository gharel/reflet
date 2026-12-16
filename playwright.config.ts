import { defineConfig } from "@playwright/test";

// La fenêtre tourne dans Chromium avec le faux cœur (mode « essai ») : aucune requête aux sources.
export default defineConfig({
  testDir: "tests-ui",
  globalSetup: "./tests-ui/prechauffer.ts",
  fullyParallel: true,
  reporter: [["list"]],
  use: { baseURL: "http://localhost:1431", locale: "fr-FR" },
  // Toujours muet : aucun son pendant les tests.
  projects: [{ name: "chromium", use: { browserName: "chromium", launchOptions: { args: ["--mute-audio"] } } }],
  webServer: {
    command: "npm run essai",
    url: "http://localhost:1431",
    reuseExistingServer: !process.env.CI,
    timeout: 60_000,
  },
});
