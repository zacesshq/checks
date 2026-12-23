# Zacess Checks

We check terminal colours, web pages, charts and generated palettes. We also provide
libraries for accessible command output and reviewing recognised text.

## Check a terminal scheme

We read Windows Terminal JSON, iTerm2 plists, Alacritty and WezTerm TOML, kitty
and Ghostty colour files and Base16 and Base24 YAML. See the
[format guide](crates/contrast/README.md) for colour pairs and limits.

```sh
cargo run --locked -p zacess-contrast -- fixtures/zacess.json
cargo run --locked -p zacess-contrast -- --level aaa --config fixtures/rules.json "fixtures/Zacess Light.itermcolors"
cargo run --locked -p zacess-contrast -- --json --strict-ansi fixtures/zacess.json
```

The last example exits 1. In Deep Contrast Dark the black slot has a ratio of 1:1 on
the background. The palette uses that slot as a background. Strict mode checks it as text.

## Other checks

- [Run selected checks and save SARIF](ACTION.md)
- [Check terminal schemes with the contrast action](ACTION.md#contrast-action)
- [Write accessible terminal output](crates/terminal/README.md)
- [Check and adjust matplotlib charts](packages/charts/README.md)

## Reading a report

We show each pair, the two colours, the measured value, its floor and a result in words.
A ratio needs 4.5:1 for text or 3:1 for the cursor against the background.
`--level aaa` raises the text floor to 7:1. A result just below the floor fails even
when it would round up. We round down for display and keep full precision in
[JSON](schema/report.schema.json).

| Result | Meaning |
| --- | --- |
| pass | The pair meets the floor. |
| fail | The pair falls below a required floor. |
| advisory | Check this background slot or simulated colour pair by hand. |
| not checked | We lack a colour or a solid sRGB surface. |

Exit 0 means no required pair failed. Exit 1 means at least one failed. Exit 2 means
the command, file or configuration could not be read. Pass one or more paths.
Windows Terminal accepts a single scheme, an array or an object with a schemes list.
Use strict JSON. iTerm2 accepts XML and binary plists with the .itermcolors extension.

## What we measure

- We check the foreground and all 16 ANSI slots on the terminal background. Black and
  bright black on dark backgrounds are advisory. White and bright white on light
  backgrounds work the same way. Use `--strict-ansi` to require them.
- We check selected text on the selection and cursor text on the cursor. For Windows
  Terminal we follow the [renderer](https://github.com/microsoft/terminal/blob/main/src/renderer/atlas/AtlasEngine.cpp)
  for selection text and use the background for block cursor text unless specified.
  iTerm2 stores the text colours separately.
- An explicit dim foreground and the dim slots listed by scheme name in
  [the configuration](fixtures/rules.json) have a 4.5:1 floor. Scheme files do not
  preserve the palette's list of dim slots. Slots run from 0 to 15.
- We compare red with green, blue with purple and yellow with cyan at both intensities
  under simulated protanopia, deuteranopia and tritanopia. An OKLab distance below
  0.04 is an advisory. Use labels or shapes alongside colour.

> [!IMPORTANT]
> A file cannot tell us which wallpaper or opacity someone applies later.
> We skip checks that need an unknown surface. Other pairs can still be measured.

Pass `--config path.json` to set `text` and `non_text` from 1 to 21, `strict_ansi`
or `dim_slots`. Command line options take precedence. Windows colours accept
`#RRGGBB` and `#AARRGGBB`. Colours with partial alpha are unavailable for checks.

## Library

```rust
use zacess_contrast::{Rules, grade, parse};

fn check(bytes: &[u8]) -> Result<(), String> {
    for scheme in parse("settings.json", bytes)? {
        let report = grade(&scheme, &Rules::default())?;
        println!("{} failed: {}", report.scheme.escape_debug(), report.failed());
    }
    Ok(())
}
```

The [contrast core](crates/contrast-core) holds the shared maths. The
[terminal crate](crates/contrast) contains the scheme readers, grading and the command line.
See [how to contribute](CONTRIBUTING.md), [accessibility](ACCESSIBILITY.md) and
[licensing](NOTICE).

## Low vision checks

Our [Playwright package](packages/low-vision/README.md) checks reflow, text
enlargement, spacing and target size against an open page. Run `npm run check:web`
after building the package and the sibling Zacess web app. The
[pytest plugin](packages/pytest-zacess/README.md) injects the same checks in Python.

## Verified colour tokens

[Generate CSS and a table of verified colour pairs](crates/tokens/README.md) from ink,
paper and highlight colours. The zacess-tokengen command and the terminal checker use the same contrast core.

## Recognised text

The [confidence component](packages/confidence/README.md) marks uncertain words
and lets readers review them in order. The [Rust converter](crates/confidence/README.md)
accepts positioned words from several recognition formats.
