# Zacess Contrast

Check the colours in a Windows Terminal JSON file or an iTerm2 colour scheme.
We show each pair, the measured value and the required contrast.

```sh
cargo install zacess-contrast
zacess-contrast settings.json
zacess-contrast --json settings.json
```

Use `--sarif` for code scanning. Exit 1 means a pair failed. Exit 2 means we
could not complete the check. See the [guide](https://github.com/zacesshq/checks#reading-a-report).
