# Workflows

[CI](ci.yml) tests the workspace and reads the generated terminal fixtures on pull
requests and changes to main. It has read access to repository contents. The
[contributing guide](../../CONTRIBUTING.md) lists the same local commands.

[Contrast action](contrast-action.yml) tests the [contrast action](../../contrast/action.yml)
on pull requests that touch it, its script or the terminal fixtures. It runs the script's unit
tests with a stand-in checker, then the action itself against a build of the contrast crate. A
plain run must pass and a strict run must fail.

The low vision job checks out Zacess separately under target/reader. It builds the
reader and runs the Playwright checks with a 44 CSS pixel minimum in Chromium and WebKit.
CI pins the reader to a reviewed commit and expects no findings. The local command
uses the sibling checkout and expects the same.

The Python job tests the chart bindings, the pytest plugin and the SARIF reports.
It runs the local composite Action with upload disabled.

The older Rust job builds and tests the terminal and contrast core crates on Rust 1.88,
the oldest version they support. The other crates follow the workspace version.

The Rust job also generates the Zacess token preset and verifies the files in place.
The browser comparison against a website checkout is a local review step.
