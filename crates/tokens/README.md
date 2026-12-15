# Verified colour tokens

We generate CSS, a JSON palette and a table of allowed pairs from three sRGB colours.
From the workspace root, give the colours in ink, paper and highlight order.

```sh
cargo run --locked -p zacess-tokengen -- '#8420aa' '#ffee88' '#ffa020' --target 4.5 --out target/brand
```

We build 11 lightness steps per seed in OKLCH and reduce chroma where the colour falls
outside sRGB. The three modes share these scales. Each mode selects its own readable roles.
The default text floor is 4.5:1. Set `--target 7` for AAA or pass a custom ratio from
1 to 21. High contrast uses at least 7:1. Focus indicators need 3:1.

## Reading the proof

- `tokens.css` supplies custom properties for light and dark modes. The system preference
  applies unless the page sets `data-theme` to light, dark or high-contrast.
- `tokens.json` contains the original colours, scales, roles and warnings about seed
  colours that could become difficult to tell apart. Use text or shapes alongside colour.
- `pairs.json` lists allowed foreground and background roles for each mode, measured
  after conversion to the exact CSS hex codes. Use focus entries for indicators only.
  We test text, muted text and links on both base surfaces. We also check ink on the
  highlight and both directions of ink on paper. A scale colour is allowed only where
  it meets the text floor. Decorative rules and lines are outside the proof.

> [!IMPORTANT]
> Only listed combinations have a proof. A command that cannot satisfy a required pair
> exits unsuccessfully before writing files. Use `--check` to compare an existing set
> against a fresh calculation without writing anything.

## Comparing the website

The Zacess preset uses a 7:1 text floor by default. The blue link hue and tinted neutrals
in [site.json](src/site.json) are existing design choices. Three brand colours alone cannot
specify them. We keep those values fixed and fail if a required pair loses contrast.

```sh
cargo run --locked -p zacess-tokengen -- '#111111' '#ffffff' '#ffd400' --preset zacess --out target/site
cargo run --locked -p zacess-tokengen -- '#111111' '#ffffff' '#ffd400' --preset zacess --out target/site --check
npm ci --ignore-scripts
npx playwright install chromium webkit
node crates/tokens/compare.mjs ../zacess-website target/site
```

The comparison reads the website's global stylesheet. In each browser we remove the
original palette from an in-memory copy, apply the generated CSS and compare computed
values and pixels with the original. We include automatic and manual theme choices and
the dark band. We recalculate the pair table against the browser values independently.
This covers the global palette. Code themes and the documentation palette come from
a separate theme release.
