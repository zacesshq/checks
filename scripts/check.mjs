import { spawnSync } from "node:child_process";
import {
  appendFileSync,
  readFileSync,
  writeFileSync,
  mkdtempSync,
} from "node:fs";
import { resolve, relative, isAbsolute, join } from "node:path";
import { fileURLToPath } from "node:url";
import { tmpdir } from "node:os";

const root = fileURLToPath(new URL("../", import.meta.url));
const work = process.cwd();
const folder = mkdtempSync(
  join(process.env.RUNNER_TEMP || tmpdir(), "zacess-"),
);
const file = join(folder, "checks.sarif");
function local(path) {
  if (
    typeof path !== "string" ||
    !path ||
    isAbsolute(path) ||
    relative(work, resolve(path)).startsWith("..") ||
    path.startsWith("-")
  )
    throw Error("Expected a repository-relative path");
  return path;
}
const config = local(process.env.CONFIG_FILE || "zacess-checks.json");
const options = JSON.parse(readFileSync(config, "utf8"));
if (
  !Object.keys(options).length ||
  Object.keys(options).some(
    (k) => !["contrast", "tokens", "lowVision"].includes(k),
  )
)
  throw Error("Choose contrast, tokens or lowVision");
const runs = [];
function setup(program, args) {
  const p = spawnSync(program, args, { cwd: root, stdio: "inherit" });
  if (p.status !== 0) throw Error("Could not prepare " + program);
}
function cli(name, args) {
  setup("cargo", ["build", "--locked", "-p", name]);
  const proc = spawnSync(
    join(process.env.CARGO_TARGET_DIR || join(root, "target"), "debug", name),
    ["--sarif", ...args],
    { encoding: "utf8", maxBuffer: 32 * 1024 * 1024 },
  );
  if (![0, 1].includes(proc.status))
    throw Error(proc.stderr || "Check could not run");
  runs.push(...JSON.parse(proc.stdout).runs);
}
if (options.contrast) {
  const { files, rules, strict } = options.contrast;
  cli("zacess-contrast", [
    ...(rules ? ["--config", local(rules)] : []),
    ...(strict ? ["--strict-ansi"] : []),
    "--",
    ...files.map(local),
  ]);
}
if (options.tokens) {
  const { seeds, out, preset, target } = options.tokens;
  if (
    !Array.isArray(seeds) ||
    seeds.length !== 3 ||
    !seeds.every((c) => /^#[a-f0-9]{6}$/i.test(c))
  )
    throw Error("Supply three hex colours");
  if (preset && preset !== "zacess") throw Error("Unknown preset");
  cli("zacess-tokengen", [
    ...seeds,
    "--check",
    "--out",
    local(out),
    ...(preset ? ["--preset", preset] : []),
    ...(target !== undefined ? ["--target", String(target)] : []),
  ]);
}
if (options.lowVision) {
  const { url, source, strict = true } = options.lowVision;
  const pageURL = new URL(url);
  if (
    pageURL.protocol !== "http:" ||
    !["localhost", "127.0.0.1", "[::1]"].includes(pageURL.hostname)
  )
    throw Error("Use a local HTTP preview");
  setup("npm", ["ci", "--ignore-scripts", "--no-audit", "--no-fund"]);
  setup("npm", ["run", "build"]);
  setup("npx", ["--no-install", "playwright", "install", "chromium"]);
  const { chromium } = await import("@playwright/test");
  const { checkLowVision, sarif } = await import(
    "../packages/low-vision/dist/index.js"
  );
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({
      reducedMotion: "reduce",
      serviceWorkers: "block",
    });
    await page.route("**/*", (route) =>
      new URL(route.request().url()).origin === pageURL.origin
        ? route.continue()
        : route.abort(),
    );
    const response = await page.goto(url);
    if (!response?.ok()) throw Error("Preview unavailable");
    if (options.lowVision.ready)
      await page.locator(options.lowVision.ready).first().waitFor();
    runs.push(
      ...sarif(await checkLowVision(page, { strict }), local(source)).runs,
    );
  } finally {
    await browser.close();
  }
}
if (!runs.length) throw Error("Enable at least one check");
writeFileSync(file, JSON.stringify({ version: "2.1.0", runs }, null, 2) + "\n");
// findings must reach the uploader before the final step fails the workflow
const failed = runs.some((run) => run.results.some((r) => r.level === "error"));
for (const run of runs)
  console.log(run.tool.driver.name, run.results.length, "findings");
if (process.env.GITHUB_OUTPUT)
  appendFileSync(
    process.env.GITHUB_OUTPUT,
    "sarif=" + file + "\nfailed=" + failed + "\n",
  );
else {
  console.log(file);
  if (failed) process.exitCode = 1;
}
