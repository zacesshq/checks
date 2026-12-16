# Zacess low vision checks

We check the page you have open, including a document or a menu. The package
runs alongside axe in Playwright Test. In a Playwright project install it with
`npm install --save-dev zacess-low-vision @playwright/test`.

From the workspace root run `npm ci --ignore-scripts`,
`npm run build`, `npm run typecheck` and `npm test`. Install the two browsers first with
`npx playwright install chromium webkit`.

```ts
import { checkLowVision, format } from "zacess-low-vision";
import { expect } from "zacess-low-vision/matchers";

await expect(page).toReflow();
const findings = await checkLowVision(page, { strict: true, screenshots: "test-results/low-vision" });
expect(findings, format(findings)).toEqual([]);
```

| Check | What we measure |
| --- | --- |
| checkReflow | Page scroll width and both viewport edges at 320 CSS pixels |
| checkResize | Twice the original computed text size, including fixed pixel and point sizes |
| checkTextSpacing | Line height 1.5, paragraph spacing 2em, letter spacing 0.12em and word spacing 0.16em |
| checkTargets | Width and height below 24 CSS pixels or 44 in strict mode |

Resize and spacing compare scroll and client sizes before checking line rectangles for
new overlaps. We also flag newly hidden labels. The checks restore the original styles and
viewport. A table can scroll inside its own region. Review results manually for intentional
overlays, spacing exceptions and equivalent controls. These checks cover the main document
and cannot establish WCAG conformance. The 44 pixel floor is a Zacess preference.

> [!IMPORTANT]
> Screenshots can include private page content. Use synthetic documents for CI.
> Supply a separate screenshot directory for each page. We save images only when requested.

Text can scroll under sticky and fixed controls. We check text collisions within
each layer. At double text size we report a focused control fully hidden by a bar
under 2.4.11. We report combined visible bar height above one third of the viewport
as a separate Zacess check called `bar-height`. Focus a control before running
the check. This samples the current focus and does not tab through the page.

For the reader test, build apps/web in a sibling zacess checkout. Set `ZACESS_ROOT`
to its absolute path if it lives elsewhere. Run `npm run check:web` from this workspace.
The runner uses the built files and a synthetic document with reduced motion enabled.
Findings and screenshots stay under target/low-vision/reader.
