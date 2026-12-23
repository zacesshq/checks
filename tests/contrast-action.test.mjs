import test from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  chmodSync,
  copyFileSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { join, resolve } from "node:path";
import { tmpdir } from "node:os";
import { escape, summarise } from "../scripts/contrast.mjs";

const script = resolve("scripts/contrast.mjs");

// a stand-in checker that prints a fixed report and lets the action be tested without a build
function fakeChecker(
  dir,
  { status, level = "error", scheme = "Bad | <b>Theme</b>" },
) {
  const sarif = {
    version: "2.1.0",
    runs: [
      {
        tool: { driver: { name: "zacess-contrast", rules: [] } },
        results: [
          {
            ruleId: "contrast/text",
            level,
            message: { text: "red on background" },
            locations: [
              {
                physicalLocation: {
                  artifactLocation: { uri: "themes/a%20b.conf" },
                  region: { startLine: 4 },
                },
              },
            ],
            properties: {
              scheme,
              pair: "red on background",
              measure: "ratio",
              value: 3.049,
              floor: 4.5,
              foreground: "#bf616a",
              background: "#2e3440",
            },
          },
        ],
      },
    ],
  };
  const json = { summary: { schemes: 2 } };
  const file = join(dir, "fake-checker.mjs");
  writeFileSync(
    file,
    `#!${process.execPath}\n` +
      `const args = process.argv.slice(2);\n` +
      `if (${status} === 2) { console.error("themes/c.conf: cannot read"); process.exit(2); }\n` +
      `process.stdout.write(JSON.stringify(args.includes("--sarif") ? ${JSON.stringify(sarif)} : ${JSON.stringify(json)}));\n` +
      `process.exitCode = ${status};\n`,
  );
  chmodSync(file, 0o755);
  return "fake-checker.mjs";
}

function action(cwd, env) {
  const summary = join(cwd, "summary.md");
  const output = join(cwd, "output.txt");
  writeFileSync(summary, "");
  writeFileSync(output, "");
  const p = spawnSync(process.execPath, [script], {
    cwd,
    env: {
      ...process.env,
      GITHUB_STEP_SUMMARY: summary,
      GITHUB_OUTPUT: output,
      RUNNER_TEMP: cwd,
      INPUT_LEVEL: "aa",
      ...env,
    },
    encoding: "utf8",
  });
  const outputs = Object.fromEntries(
    readFileSync(output, "utf8")
      .split("\n")
      .filter(Boolean)
      .map((line) => line.split(/=(.*)/s).slice(0, 2)),
  );
  return { p, summary: readFileSync(summary, "utf8"), outputs };
}

function workspace() {
  const cwd = mkdtempSync(join(tmpdir(), "contrast-action-"));
  mkdirSync(join(cwd, "themes"));
  writeFileSync(join(cwd, "themes", "a b.conf"), "background #000000\n");
  writeFileSync(join(cwd, "themes", "c.conf"), "background #000000\n");
  return cwd;
}

test("a failing pair is listed in the summary with the scheme name escaped", () => {
  const cwd = workspace();
  const binary = fakeChecker(cwd, { status: 1 });
  const { p, summary, outputs } = action(cwd, {
    INPUT_FILES: "themes/*.conf",
    INPUT_BINARY: binary,
  });
  assert.equal(p.status, 0, p.stderr);
  assert.equal(outputs.failed, "true");
  assert.match(
    summary,
    /\*\*Result: Fail\.\*\* 1 required pair failed in 1 of 2 schemes\./,
  );
  assert.match(summary, /Bad \\\| &lt;b&gt;Theme&lt;\/b&gt;/);
  assert.match(
    summary,
    /3\.04:1 \| 4\.5:1 \| #bf616a on #2e3440 \| themes\/a b\.conf:4 \|/,
  );
  assert.ok(JSON.parse(readFileSync(outputs.sarif, "utf8")).runs);
  assert.ok(JSON.parse(readFileSync(outputs.json, "utf8")).summary);
});

test("advisories alone pass and fold into a details block", () => {
  const cwd = workspace();
  const binary = fakeChecker(cwd, { status: 0, level: "warning" });
  const { p, summary, outputs } = action(cwd, {
    INPUT_FILES: "themes/c.conf\n\nthemes/a b.conf",
    INPUT_BINARY: binary,
  });
  assert.equal(p.status, 0, p.stderr);
  assert.equal(outputs.failed, "false");
  assert.match(summary, /\*\*Result: Pass\.\*\*/);
  assert.match(summary, /<details><summary>Advisories \(1\)<\/summary>/);
});

test("inputs are checked before the checker runs", () => {
  const cwd = workspace();
  const binary = fakeChecker(cwd, { status: 0 });
  for (const [env, expected] of [
    [{ INPUT_FILES: "../outside.conf" }, /repository-relative/],
    [{ INPUT_FILES: "/etc/passwd" }, /repository-relative/],
    [{ INPUT_FILES: "themes/*.toml" }, /No files match/],
    [{ INPUT_FILES: "" }, /at least one/],
    [{ INPUT_FILES: "themes/c.conf", INPUT_LEVEL: "a" }, /aa or aaa/],
    [{ INPUT_FILES: "themes/c.conf", INPUT_WALLPAPER: "black" }, /wallpaper/],
    [
      {
        INPUT_FILES: "themes/c.conf",
        INPUT_VERSION: "latest",
        INPUT_BINARY: "",
      },
      /version/,
    ],
  ]) {
    const { p } = action(cwd, { INPUT_BINARY: binary, ...env });
    assert.equal(p.status, 2, JSON.stringify(env));
    assert.match(p.stderr, expected);
  }
});

test("a checker error fails the step with its message", () => {
  const cwd = workspace();
  const binary = fakeChecker(cwd, { status: 2 });
  const { p, outputs } = action(cwd, {
    INPUT_FILES: "themes/c.conf",
    INPUT_BINARY: binary,
  });
  assert.equal(p.status, 2);
  assert.match(p.stderr, /themes\/c\.conf: cannot read/);
  assert.equal(outputs.failed, undefined);
});

test("escape keeps markdown and HTML inert", () => {
  assert.equal(escape("a|b`c<d>&[e]\nf"), "a\\|b\\`c&lt;d&gt;&amp;\\[e\\] f");
});

test("older SARIF without properties still summarises", () => {
  const { markdown, failed } = summarise({
    runs: [
      {
        results: [
          { level: "error", message: { text: "x / red (ratio 2, floor 4.5)" } },
        ],
      },
    ],
  });
  assert.ok(failed);
  assert.match(markdown, /x \/ red \(ratio 2, floor 4\.5\)/);
});

// runs only when a real build is named, as the contrast action workflow does
test(
  "the real checker runs end to end",
  { skip: !process.env.ZACESS_CONTRAST_BIN },
  () => {
    const cwd = workspace();
    copyFileSync(process.env.ZACESS_CONTRAST_BIN, join(cwd, "zacess-contrast"));
    chmodSync(join(cwd, "zacess-contrast"), 0o755);
    copyFileSync(
      resolve("fixtures/zacess.json"),
      join(cwd, "themes", "zacess.json"),
    );
    const pass = action(cwd, {
      INPUT_FILES: "themes/zacess.json",
      INPUT_BINARY: "zacess-contrast",
    });
    assert.equal(pass.p.status, 0, pass.p.stderr);
    assert.equal(pass.outputs.failed, "false");
    assert.match(
      pass.summary,
      /Result: Pass\.\*\* Every required pair meets its floor in 10 schemes/,
    );
    const strict = action(cwd, {
      INPUT_FILES: "themes/zacess.json",
      INPUT_BINARY: "zacess-contrast",
      INPUT_STRICT_ANSI: "true",
    });
    assert.equal(strict.outputs.failed, "true");
    assert.match(strict.summary, /Zacess Deep Contrast Dark/);
  },
);
