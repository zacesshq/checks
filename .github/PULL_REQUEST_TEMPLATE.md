## What changed

<!-- What changed and why. -->

## Closes

<!-- Closes #N -->

## How it was checked

<!-- The commands run and anything checked by hand. -->

- [ ] Rust changes pass `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings` and `cargo test --locked --workspace`
- [ ] Browser changes pass `npm run build`, `npm run typecheck`, `npm run lint` and `npm test`
- [ ] Python changes pass the plugin, chart and SARIF tests
- [ ] A changed floor or rule has a test that fails below it and passes at it

## Accessibility impact

- [ ] No check got weaker: a pair or page that failed before still fails (tick this too when no check changed)
- [ ] Every result is written in words, so the report never relies on colour alone
- [ ] Terminal output still reads well with a screen reader and with colour turned off

## Before submitting

- [ ] I have read the [Code of Conduct](https://github.com/zacesshq/checks/blob/main/CODE_OF_CONDUCT.md) and [CONTRIBUTING.md](https://github.com/zacesshq/checks/blob/main/CONTRIBUTING.md)

## AI use

**Required.** Tick one, following the [AI policy](https://github.com/zacesshq/.github/blob/main/AI_POLICY.md). Dictation, translation and spelling tools do not count.

- [ ] None
- [ ] Assisted: I wrote it and AI helped with parts
- [ ] Generated: AI wrote most or all of it and I reviewed and tested every part

**Required.** Tick this too:

- [ ] I wrote this title and description myself and I understand every change in it.

If you ticked Assisted or Generated, say which parts and how you checked them:
