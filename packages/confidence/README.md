# Confidence marks for recognised text

Use `npm install zacess-confidence` and import `zacess-confidence` in a bundled app.
For the example below serve the package files together.

Run `python3 -m http.server 8080 --bind 127.0.0.1 --directory packages/confidence`
from the workspace and open the [local demo](http://127.0.0.1:8080/demo.html).
The demo reads a small sample from the circuit notes. It makes no requests for
recognition or document storage.

```html
<zacess-confidence></zacess-confidence>
<script type="module">
  import "./confidence.js";
  document.querySelector("zacess-confidence").words = [
    { text: "160", confidence: 0.93, left: 727, top: 637, width: 58, height: 25 },
    { text: "Q", confidence: 0.93, left: 798, top: 638, width: 23, height: 24 }
  ];
</script>
```

Serve the module with its en-GB.json catalogue. Use the [Rust converter](https://github.com/zacesshq/checks/blob/main/crates/confidence/README.md)
for Tesseract TSV, hOCR XHTML and ALTO XML. Pass words in reading order. The
component reflows their text and keeps the source rectangles in data-bounds.
It never interprets recognised text as markup.

We flag prose below 80% and numbers, symbols and units below 95%. A short
word after a number can be a misread unit. The numbers threshold must stay above
the words threshold. Each mark has a dotted underline, a question mark and a
spoken prefix. The next button moves focus and wraps to the first mark.

## Existing reader markup

For existing documents use `bindDocument(root, labels)` on a separate component
with locale, prefix, summary and hint strings. The component preserves marked
spans and the core's scores. It updates spoken labels and shows the translated
summary in the host. This mode keeps the document's own styles and controls.
