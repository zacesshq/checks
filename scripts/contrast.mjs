// runs the standalone zacess-contrast checker for the contrast action and writes a job summary
import { releaseBinary } from "./binary.mjs";
import { spawnSync } from "node:child_process";
import {
  appendFileSync,
  existsSync,
  globSync,
  mkdtempSync,
  realpathSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { isAbsolute, join, relative, resolve } from "node:path";
import { tmpdir } from "node:os";
import { pathToFileURL } from "node:url";

const work = process.cwd();

export function local(path) {
  if (
    typeof path !== "string" ||
    !path ||
    isAbsolute(path) ||
    path.startsWith("-") ||
    /[\r\n\0]/.test(path) ||
    relative(work, resolve(path)).startsWith("..")
  )
    throw Error(
      "Expected a repository-relative path, not " + JSON.stringify(path),
    );
  const full = resolve(path);
  // a symbolic link could point outside the checkout
  if (existsSync(full) && relative(work, realpathSync(full)).startsWith(".."))
    throw Error("Expected a file inside the repository: " + path);
  return path;
}

// one pattern per line, since scheme names often hold spaces
export function expand(input) {
  const files = [];
  for (const line of String(input ?? "").split(/\r?\n/)) {
    const pattern = line.trim();
    if (!pattern) continue;
    local(pattern);
    const matches = /[*?[\]{}]/.test(pattern)
      ? globSync(pattern, { cwd: work }).sort()
      : [pattern];
    if (!matches.length)
      throw Error("No files match " + JSON.stringify(pattern));
    for (const match of matches) {
      local(match);
      if (
        existsSync(match) &&
        statSync(match).isFile() &&
        !files.includes(match)
      )
        files.push(match);
      else if (!existsSync(match)) throw Error("No such file: " + match);
    }
  }
  if (!files.length) throw Error("Set files to at least one scheme file");
  return files;
}

// markdown and HTML in a scheme name must not change the summary
export function escape(text) {
  return String(text ?? "")
    .replace(/[\r\n]+/g, " ")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/([\\`*_[\]|])/g, "\\$1");
}

function plural(n, word) {
  return n + " " + word + (n === 1 ? "" : "s");
}

export function summarise(log, schemes) {
  const results = log.runs.flatMap((run) => run.results);
  const by = (level) => results.filter((r) => r.level === level);
  const errors = by("error");
  const warnings = by("warning");
  const notes = by("note");
  // two files can hold schemes with the same name, which is why the file is part of the key
  const failedSchemes = new Set(
    errors.map(
      (r) =>
        (r.locations?.[0]?.physicalLocation?.artifactLocation?.uri ?? "") +
        "\0" +
        (r.properties?.scheme ?? r.message.text),
    ),
  ).size;
  const lines = ["## Zacess Contrast", ""];
  const scope =
    schemes === undefined
      ? ""
      : " in " + failedSchemes + " of " + plural(schemes, "scheme");
  lines.push(
    errors.length
      ? `**Result: Fail.** ${plural(errors.length, "required pair")} failed${scope}.`
      : `**Result: Pass.** Every required pair meets its floor${schemes === undefined ? "" : " in " + plural(schemes, "scheme")}.`,
    "",
    "| Result | Count |",
    "| --- | --- |",
    `| Failed | ${errors.length} |`,
    `| Advisory | ${warnings.length} |`,
    `| Not checked | ${notes.length} |`,
    "",
  );
  const table = (rows, limit = 100) => {
    const out = [
      "| Scheme | Pair | Measured | Floor | Colours | File |",
      "| --- | --- | --- | --- | --- | --- |",
    ];
    for (const r of rows.slice(0, limit)) {
      const p = r.properties;
      const file = r.locations?.[0]?.physicalLocation;
      const where =
        (file?.artifactLocation?.uri ?? "") +
        (file?.region?.startLine ? ":" + file.region.startLine : "");
      if (p?.pair) {
        const value =
          p.value === null || p.value === undefined
            ? "not measured"
            : p.measure === "ratio"
              ? (Math.floor(p.value * 100) / 100).toFixed(2) + ":1"
              : (Math.floor(p.value * 1000) / 1000).toFixed(3);
        const floor = p.measure === "ratio" ? p.floor + ":1" : String(p.floor);
        const colours = [p.foreground, p.background]
          .filter(Boolean)
          .join(" on ");
        out.push(
          `| ${escape(p.scheme)} | ${escape(p.pair)} | ${value} | ${floor} | ${escape(colours)} | ${escape(decodeURI(where))} |`,
        );
      } else {
        // older releases carry the details only in the message
        out.push(
          `| ${escape(r.message.text)} | | | | | ${escape(decodeURI(where))} |`,
        );
      }
    }
    if (rows.length > limit)
      out.push("", `${rows.length - limit} more are in the SARIF report.`);
    return out;
  };
  if (errors.length) lines.push("### Failed pairs", "", ...table(errors), "");
  for (const [title, rows] of [
    ["Advisories", warnings],
    ["Not checked", notes],
  ]) {
    if (!rows.length) continue;
    lines.push(
      `<details><summary>${title} (${rows.length})</summary>`,
      "",
      ...table(rows),
      "",
      "</details>",
      "",
    );
  }
  return { markdown: lines.join("\n") + "\n", failed: errors.length > 0 };
}

async function checker(folder) {
  const binary = process.env.INPUT_BINARY;
  if (binary) {
    local(binary);
    if (!existsSync(binary))
      throw Error("No zacess-contrast build at " + binary);
    return resolve(binary);
  }
  const version = process.env.INPUT_VERSION || "0.3.0";
  if (!/^\d+\.\d+\.\d+$/.test(version))
    throw Error("Set version to a release such as 0.3.0");
  if (process.platform === "linux" && process.arch === "x64")
    return releaseBinary(
      "zacess-contrast",
      "v" + version,
      folder,
      fetch,
      "zacesshq/contrast",
    );
  const install = spawnSync(
    "cargo",
    [
      "install",
      "--locked",
      "--version",
      "=" + version,
      "--root",
      folder,
      "zacess-contrast",
    ],
    { stdio: "inherit" },
  );
  if (install.status !== 0)
    throw Error(
      "Could not install zacess-contrast " +
        version +
        ". Install stable Rust or set binary.",
    );
  return join(
    folder,
    "bin",
    "zacess-contrast" + (process.platform === "win32" ? ".exe" : ""),
  );
}

function run(executable, args) {
  const proc = spawnSync(executable, args, {
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
  });
  if (proc.error) throw proc.error;
  if (![0, 1].includes(proc.status))
    throw Error((proc.stderr || "zacess-contrast could not run").trim());
  return proc.stdout;
}

export async function main(env = process.env) {
  const files = expand(env.INPUT_FILES);
  const level = (env.INPUT_LEVEL || "aa").toLowerCase();
  if (!["aa", "aaa"].includes(level)) throw Error("Set level to aa or aaa");
  const options = ["--level", level];
  if (env.INPUT_CONFIG) options.push("--config", local(env.INPUT_CONFIG));
  if (env.INPUT_STRICT_ANSI === "true") options.push("--strict-ansi");
  if (env.INPUT_WALLPAPER) {
    if (!/^#[0-9a-fA-F]{6}$/.test(env.INPUT_WALLPAPER))
      throw Error("Set wallpaper to a colour such as #000000");
    options.push("--wallpaper", env.INPUT_WALLPAPER);
  }
  const folder = mkdtempSync(
    join(env.RUNNER_TEMP || tmpdir(), "zacess-contrast-"),
  );
  const executable = await checker(folder);
  const sarifText = run(executable, [...options, "--sarif", "--", ...files]);
  const jsonText = run(executable, [...options, "--json", "--", ...files]);
  const sarifFile = join(folder, "contrast.sarif");
  const jsonFile = join(folder, "contrast.json");
  writeFileSync(sarifFile, sarifText);
  writeFileSync(jsonFile, jsonText);
  const report = JSON.parse(jsonText);
  // releases before 0.3.0 print a bare list of reports
  const schemes = Array.isArray(report)
    ? report.length
    : report.summary?.schemes;
  const { markdown, failed } = summarise(JSON.parse(sarifText), schemes);
  if (env.GITHUB_STEP_SUMMARY)
    appendFileSync(env.GITHUB_STEP_SUMMARY, markdown);
  if (env.GITHUB_OUTPUT)
    appendFileSync(
      env.GITHUB_OUTPUT,
      `sarif=${sarifFile}\njson=${jsonFile}\nfailed=${failed}\n`,
    );
  else {
    console.log(sarifFile);
    if (failed) process.exitCode = 1;
  }
  return { failed, sarifFile, jsonFile };
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  main().catch((error) => {
    console.error(error.message);
    process.exitCode = 2;
  });
}
