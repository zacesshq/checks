# Run Zacess Checks

Select checks in a repository-relative JSON file. Omit a section to turn it off.
The [minimal example](fixtures/action.json) runs the terminal checker.

```json
{
  "contrast": {"files": ["themes/dark.json"], "rules": "themes/rules.json"},
  "tokens": {"seeds": ["#111111", "#ffffff", "#ffd400"], "preset": "zacess", "out": "styles"},
  "lowVision": {"url": "http://127.0.0.1:4173/", "source": "index.html", "strict": true}
}
```

Use a Linux runner with stable Rust for the native checks and Node 24 for the runner.
For low vision, install Chromium's system dependencies and start a local HTTP preview
before the step. We load only the preview origin. Set `ready` to a selector for a
page that finishes rendering asynchronously. Use a synthetic page. We run Chromium
with reduced motion and strict 44 pixel targets by default. The token check compares
files without rewriting them. The output directory must contain the three generated files.

## Workflow step

This example assumes the action is in a separate checkout under .github/zacess.
Our own CI uses the action at the root. Pin an external checkout to a reviewed commit.

```yaml
- uses: ./.github/zacess
  id: accessibility
  with:
    config: zacess-checks.json
    upload: 'false'
```

The `sarif` output gives the file path. To upload, enable code scanning for the repository,
grant the job `contents: read` and `security-events: write` and set `upload` to true.
Private repositories may also need `actions: read`. Use only trusted code with write
permissions. We upload before returning a failure for errors. Warnings remain visible.
GitHub documents [SARIF uploads](https://docs.github.com/en/code-security/how-tos/find-and-fix-code-vulnerabilities/integrate-with-existing-tools/upload-sarif-file).

## Local checks

From the workspace run `CONFIG_FILE=fixtures/action.json node scripts/check.mjs`.
The runner prints the report path and exits 1 for error findings. Use `--sarif`
with either Rust command to get a log on standard output. With the low vision kit
call `sarif(findings, "index.html")` and serialise the result as JSON. File locations
identify the input or generated file. Browser messages include the selector.

Run `npm ci --ignore-scripts` and `npm run build` first. Install pytest, jsonschema
and PyYAML and run `python -m pytest tests/test_sarif.py`. The test verifies the
pinned [OASIS schema](https://github.com/oasis-tcs/sarif-spec/blob/d428b42f8d4770c02cad2978d55b17252462eb2b/sarif-2.1/schema/sarif-schema-2.1.0.json)
against its SHA-256 digest. The first run downloads it into target.
