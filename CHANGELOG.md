# Changelog

## [Unreleased]

### Added

- A contrast action at `zacesshq/checks/contrast` runs the standalone
  [Zacess Contrast](https://github.com/zacesshq/contrast) checker on the scheme files you
  list. The job summary names each failing pair with its colours, ratio, floor and line.
  Advisories and unmeasured pairs fold into their own sections.

## [0.2.1] - 2026-12-16

- `zacess-terminal` and `zacess-contrast-core` now support Rust 1.88. CI builds and tests
  both on that version. The other crates still need Rust 1.99.

## [0.2.0] - 2026-12-16

### Added

- Check Alacritty, kitty, Ghostty and WezTerm schemes, plus Base16 and Base24 palettes.
  Each colour is paired the way that terminal draws it. A colour the file leaves out is
  shown as missing.
- Check explicit dim colours and the cursor border where a scheme sets them.

### Changed

- The contrast checker stops with a clear message on a file that is too large.

## [0.1.0] - 2026-12-16

- Check a Windows Terminal or iTerm2 palette for low contrast. We report the colours,
  the measured ratio and whether each pair passes. Colour vision simulations flag
  pairs that may be hard to tell apart.
- Generate CSS from three brand colours and see which combinations meet the contrast floor.
- Test a page at narrow widths, with larger text and with extra spacing. The Playwright
  kit and pytest plugin use the same checks. Both can also measure target sizes.
- Run selected checks in one GitHub Action. Read the job summary or use the SARIF
  report for code scanning. The command line tools also support plain text and JSON.
- Check Matplotlib line, bar and scatter charts and fix common problems in place.
  We set adjustable defaults for type size, line weight, markers and contrast.
- Mark uncertain words in recognised text with a web component. A Rust library converts
  recognition results to a shared format.
- Write accessible terminal output in Rust. A command flag takes precedence over
  the screen reader setting for that run.
- We added forms for bugs, incorrect results and check requests, a pull request
  template, code owners and monthly dependency updates.
