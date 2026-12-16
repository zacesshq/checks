# Contributing to Zacess Checks

Use stable Rust with edition 2024 support. Run the checks at the workspace root.

```sh
cargo fmt --all --check
cargo check --locked --workspace --all-targets
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --release --locked --workspace
target/release/zacess-contrast --config fixtures/rules.json fixtures/zacess.json fixtures/*.itermcolors
```

Keep `zacess-terminal` and `zacess-contrast-core` working on Rust 1.88. CI tests both
on that version.

For a new pairing, include a small example with the expected colours, the renderer
behaviour that justifies them and tests on both sides of the floor. Keep decisions
on raw values. Update the [schema](schema/report.schema.json) for report changes.

We use generated files from Zacess Themes in fixtures. Replace them from the same
palette revision and keep the licence with them. Check the separate list of dim slots.

> [!IMPORTANT]
> Strip personal paths, hostnames and commands from terminal settings before sharing a case.

## Browser checks

Use Node 24 and run `npm ci --ignore-scripts`, `npm run build`, `npm run typecheck`
and `npm run lint`. Install Chromium and WebKit with `npx playwright install chromium webkit`.
Run `npm test` for the test pages. The [reader instructions](packages/low-vision/README.md)
and [palette comparison](crates/tokens/README.md) describe the two local integrations.

## Terminal and Python packages

See the [terminal guide](crates/terminal/README.md) for the flag precedence tests
and Profile comparison. Use a Python 3.12 virtual environment after the npm build.
The [pytest guide](packages/pytest-zacess/README.md), [chart tests](packages/charts/README.md)
and [Action test](ACTION.md) cover the packages in the Python job.
Run the plugin tests with `-W error::pytest.PytestDeprecationWarning`.
Use synthetic pages, figures and documents when recording examples.
