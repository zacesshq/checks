import test from "node:test";
import assert from "node:assert/strict";
import {
  mkdtempSync,
  readFileSync,
  writeFileSync,
  copyFileSync,
} from "node:fs";
import { join, resolve } from "node:path";
import { tmpdir } from "node:os";
import { createHash } from "node:crypto";
import { spawnSync } from "node:child_process";
import { releaseBinary } from "../scripts/binary.mjs";

test("only verified release bytes can run", async () => {
  const dir = mkdtempSync(join(tmpdir(), "verify-"));
  const hash = createHash("sha256").update("verified").digest("hex");
  const mock = (body) => async (url) =>
    new Response(
      url.endsWith("SHA256SUMS")
        ? hash + "  zacess-contrast-linux-x64\n"
        : body,
    );
  await assert.rejects(
    releaseBinary("zacess-contrast", "v0.1.0", dir, mock("wrong")),
    /Checksum/,
  );
  await releaseBinary("zacess-contrast", "v0.1.0", dir, mock("verified"));
});
test("consumer gets the summary and report before failure", () => {
  const cwd = mkdtempSync(join(tmpdir(), "consumer-"));
  const config = "checks.json";
  copyFileSync("fixtures/zacess.json", join(cwd, "theme.json"));
  for (const strict of [false, true]) {
    const summary = join(cwd, "summary-" + strict);
    writeFileSync(
      join(cwd, config),
      JSON.stringify({ contrast: { files: ["theme.json"], strict } }),
    );
    const p = spawnSync(process.execPath, [resolve("scripts/check.mjs")], {
      cwd,
      env: {
        ...process.env,
        CONFIG_FILE: config,
        GITHUB_OUTPUT: "",
        GITHUB_STEP_SUMMARY: summary,
        ZACESS_REF: "",
      },
      encoding: "utf8",
    });
    assert.equal(p.status, Number(strict), p.stderr);
    assert.ok(readFileSync(summary, "utf8").includes(strict ? "Fail" : "Pass"));
    const report = JSON.parse(readFileSync(p.stdout.trim().split("\n").at(-1)));
    assert.equal(report.runs.length, 1);
  }
});

test("rejects invalid inputs before building tools", () => {
  const cwd = mkdtempSync(join(tmpdir(), "invalid-"));
  for (const [config, expected] of [
    [
      { lowVision: { url: "https://example.org", source: "index.html" } },
      /local HTTP preview/,
    ],
    [{ lowVision: { url: "http://localhost:4000" } }, /lowVision.source/],
    [{ contrast: { files: ["../theme.json"] } }, /repository-relative/],
    [
      {
        tokens: { out: "../styles", seeds: ["#000000", "#111111", "#222222"] },
      },
      /repository-relative/,
    ],
  ]) {
    writeFileSync(join(cwd, "zacess-checks.json"), JSON.stringify(config));
    const result = spawnSync(process.execPath, [resolve("scripts/check.mjs")], {
      cwd,
      env: { ...process.env, CONFIG_FILE: "" },
      encoding: "utf8",
    });
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, expected);
  }
});
