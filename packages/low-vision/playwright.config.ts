import { defineConfig } from "@playwright/test";
import { resolve } from "node:path";

const reader =
  process.env.npm_lifecycle_event === "check:web" ||
  process.argv.some((a) => a.includes("reader.spec"));
const port = 4186;
export default defineConfig({
  timeout: 60000,
  workers: 1,
  reporter: "list",
  outputDir: resolve("../../target/low-vision", reader ? "reader" : "kit"),
  projects: ["chromium", "webkit"].map((name) => ({
    name,
    use: { browserName: name as "chromium" | "webkit" },
  })),
  use: {
    baseURL: "http://127.0.0.1:" + port,
    viewport: { width: 1280, height: 900 },
    reducedMotion: "reduce",
  },
  webServer: reader
    ? {
        command:
          "npm exec -w apps/web -- vite preview --port " +
          port +
          " --host 127.0.0.1 --strictPort",
        cwd: process.env.ZACESS_ROOT ?? resolve("../../../zacess"),
        url: "http://127.0.0.1:" + port,
        reuseExistingServer: false,
      }
    : undefined,
});
