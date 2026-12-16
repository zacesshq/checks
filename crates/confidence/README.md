# Recognised words

We convert one page at a time into a list of positioned words in reading order.
Each word has text, a confidence from 0 to 1 and left, top, width and height in
the source coordinate system. Source positions stay available for inspecting a scan.

| Function | Input |
| --- | --- |
| from_tsv | Tesseract word rows with or without the standard header |
| from_hocr | Well-formed hOCR XHTML with bbox and x_wconf |
| from_alto | ALTO String elements with WC and position attributes |
| from_json | An array of words in the common format |

`Word::tesseract` converts percentages and clamps engine sentinel values.
The reader uses this conversion for native and browser imports. A recognition
engine still needs to supply the words. We never fetch a scan.

```rust
let words = zacess_confidence::from_tsv(tsv)?;
let json = serde_json::to_string(&words)?;
```

The [web component](https://github.com/zacesshq/checks/blob/main/packages/confidence/README.md) accepts this list as data.
Run `cargo test --locked -p zacess-confidence` from the workspace.
