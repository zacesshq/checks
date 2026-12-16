# Run Zacess Checks

Keep one file named `zacess-checks.json` in the root of your repository.
We run the sections you include. This example checks a Windows Terminal scheme.

```json
{
  "contrast": { "files": ["themes/dark.json"] }
}
```

Use the matching release tag. The first release will be v0.1.0.

```yaml
name: Accessibility
on: [pull_request]
permissions:
  contents: read
jobs:
  check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1
        with:
          persist-credentials: false
      - uses: zacesshq/checks@v0.1.0
        id: checks
```

The job summary gives a result in words and counts for each check. Errors fail the
job after we write the report. The `sarif` output gives its path. To use a different
file set the `config` input to its relative path. To send results to code scanning
set `upload` to `true` on trusted runs with code scanning enabled and
`security-events: write`. Only enable write access on trusted branches.

## More checks

```json
{
  "contrast": {"files": ["themes/dark.json"], "rules": "themes/rules.json"},
  "tokens": {"seeds": ["#111111", "#ffffff", "#ffd400"], "preset": "zacess", "out": "styles"},
  "lowVision": {"url": "http://127.0.0.1:4173/", "source": "index.html", "strict": true}
}
```

The token check compares files in an existing directory. For low vision start a
local HTTP preview before the Action. We allow requests to that origin only.
Use synthetic data. Set `ready` to a selector if content appears asynchronously.
We use reduced motion and strict 44 pixel targets by default.

Use Node 24 with npm. We install the locked browser packages and Chromium when
needed. Self-hosted runners also need the Chromium system libraries. On Linux x64
we download only the selected native tools from the matching release and verify
each against SHA256SUMS before running it. A missing or mismatched asset stops
the check. Other platforms and local checkouts build from source with stable Rust.

## Local verification

Run `npm ci --ignore-scripts`, `npm run build` and `node --test tests/consumer.test.mjs`.
With pytest, PyYAML and jsonschema installed run `python -m pytest tests/test_sarif.py`.
The first run downloads the pinned OASIS schema and checks its digest.
