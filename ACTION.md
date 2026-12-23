# Run Zacess Checks

Keep one file named `zacess-checks.json` in the root of your repository.
We run the sections you include. This example checks a Windows Terminal scheme.

```json
{
  "contrast": { "files": ["themes/dark.json"] }
}
```

Pin a release tag, such as v0.2.1.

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
      - uses: zacesshq/checks@v0.2.1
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

## Contrast action

The contrast action runs the standalone [Zacess Contrast](https://github.com/zacesshq/contrast)
checker on the scheme files you list. It reads Windows Terminal, iTerm2, Alacritty, kitty,
Ghostty and WezTerm schemes plus Base16 and Base24 palettes. List one path or glob pattern per
line, since scheme names often hold spaces.

```yaml
      - uses: zacesshq/checks/contrast@v0.3.0
        id: contrast
        with:
          files: |
            editors/terminals/windows-terminal/*.json
            editors/terminals/kitty/*.conf
          level: aaa
```

| Input | Default | Meaning |
| --- | --- | --- |
| `files` | required | Repository-relative files or glob patterns, one per line |
| `level` | `aa` | `aa` holds text to 4.5:1 and `aaa` to 7:1 |
| `config` | none | A repository-relative JSON configuration for zacess-contrast |
| `strict-ansi` | `false` | Hold black and white background slots to the text floor |
| `wallpaper` | none | The colour behind a translucent window, such as `#000000` |
| `version` | `0.3.0` | The zacess-contrast release to run |
| `binary` | none | A repository-relative zacess-contrast build to run instead |
| `upload` | `false` | Send the SARIF to code scanning. Needs `security-events: write` |
| `fail-on-findings` | `true` | Fail the job when a required pair fails |

The job summary gives the result in words with counts. A table lists each failing pair with
its scheme, measured ratio, floor, colours and the line it is written on. Advisories and
pairs that could not be measured sit in their own collapsed sections. The `sarif`, `json`
and `failed` outputs give both reports and the result. The summary is written before the
job fails. The reports are always there.

On Linux x64 we download `zacess-contrast-linux-x64` from the matching
[release](https://github.com/zacesshq/contrast/releases) and verify it against SHA256SUMS
before running it. Other platforms install the same version with `cargo install`, which
needs stable Rust.

## Local verification

Run `npm ci --ignore-scripts`, `npm run build`, `node --test tests/consumer.test.mjs` and
`node --test tests/contrast-action.test.mjs`.
With pytest, PyYAML and jsonschema installed run `python -m pytest tests/test_sarif.py`.
The first run downloads the pinned OASIS schema and checks its digest.
