import { releaseBinary } from "./binary.mjs";
import { spawnSync } from "node:child_process";
import {
  appendFileSync,
  realpathSync,
  existsSync,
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
  const resolved = resolve(path);
  if (
    /[\r\n\0]/.test(path) ||
    (existsSync(resolved) &&
      relative(work, realpathSync(resolved)).startsWith(".."))
  )
    throw Error("Expected a local file");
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
const tag = process.env.ZACESS_REF;
async function cli(name, args) {
  let executable;
  if (
    process.platform === "linux" &&
    process.arch === "x64" &&
    /^v\d+\.\d+\.\d+$/.test(tag)
  ) {
    executable = await releaseBinary(name, tag, folder);
  } else {
    setup("cargo", ["build", "--locked", "-p", name]);
    executable = join(
      process.env.CARGO_TARGET_DIR || join(root, "target"),
      "debug",
      name,
    );
  }
  const proc = spawnSync(executable, ["--sarif", ...args], {
    encoding: "utf8",
    maxBuffer: 32 * 1024 * 1024,
  });
  if (![0, 1].includes(proc.status))
    throw Error(proc.stderr || "Check could not run");
  runs.push(...JSON.parse(proc.stdout).runs);
}
if (options.lowVision) {
  const { url, source } = options.lowVision;
  if (!URL.canParse(url))
    throw Error("Set lowVision.url to a running local HTTP preview.");
  const preview = new URL(url);
  if (
    preview.protocol !== "http:" ||
    !["localhost", "127.0.0.1", "[::1]"].includes(preview.hostname)
  )
    throw Error("Use a local HTTP preview");
  if (!source)
    throw Error("Set lowVision.source to a repository-relative file.");
  local(source);
  const [major, minor] = process.versions.node.split(".").map(Number);
  if (
    major < 22 ||
    (major === 22 && minor < 12) ||
    spawnSync("npm", ["--version"]).status !== 0 ||
    spawnSync("npx", ["--version"]).status !== 0
  )
    throw Error(
      "Install Node 24 with npm and npx before the low vision check.",
    );
}
if (options.contrast) {
  const { files, rules, strict } = options.contrast;
  await cli("zacess-contrast", [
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
  await cli("zacess-tokengen", [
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
  setup("npm", ["ci", "--ignore-scripts", "--no-audit", "--no-fund"]);
  setup("npm", ["run", "build"]);
  setup("npx", ["--no-install", "playwright", "install", "chromium"]);
  const { chromium } = await import("@playwright/test");
  const { checkLowVision, sarif } =
    await import("../packages/low-vision/dist/index.js");
  const browser = await chromium.launch().catch((error) => {
    throw new Error(
      "Chromium could not start. Install Playwright Chromium system dependencies on this runner.",
      { cause: error },
    );
  });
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
    const response = await page.goto(url).catch(() => {
      throw Error(
        "Start the local preview at lowVision.url before this check.",
      );
    });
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
if (process.env.GITHUB_STEP_SUMMARY) {
  const rows = runs.map((run) => {
    const count = (level) =>
      run.results.filter((r) => r.level === level).length;
    return [
      "",
      run.tool.driver.name,
      count("error") ? "Fail" : "Pass",
      count("error"),
      count("warning"),
      count("note"),
      "",
    ].join(" | ");
  });
  appendFileSync(
    process.env.GITHUB_STEP_SUMMARY,
    [
      "## Zacess Checks",
      "",
      "| Check | Result | Errors | Warnings | Notes |",
      "| --- | --- | --- | --- | --- |",
      ...rows,
      "",
    ].join("\n"),
  );
}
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
