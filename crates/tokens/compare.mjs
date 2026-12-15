import { chromium, webkit } from "@playwright/test";
import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import { resolve } from "node:path";

const [website, output] = process.argv.slice(2);
if (!website || !output)
  throw new Error("Pass a website checkout and a generated token directory");
const source = await readFile(
  resolve(website, "src/styles/global.css"),
  "utf8",
);
const css = await readFile(resolve(output, "tokens.css"), "utf8");
const tokens = JSON.parse(
  await readFile(resolve(output, "tokens.json"), "utf8"),
);
const pairs = JSON.parse(await readFile(resolve(output, "pairs.json"), "utf8"));

// use the rendered channels to catch mistakes in selectors, the cascade or the CSS serialiser
function luminance(hex) {
  const values = hex
    .slice(1)
    .match(/../g)
    .map((n) => parseInt(n, 16) / 255)
    .map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
  return values[0] * 0.2126 + values[1] * 0.7152 + values[2] * 0.0722;
}

const sample = `<section class="wrap"><h1>Zacess</h1><p class="status">Ready</p>
<a href="#reader">Read a document</a> <mark>Highlighted text</mark>
<button class="button primary">Open</button></section>`;
for (const engine of [chromium, webkit]) {
  const browser = await engine.launch();
  try {
    const page = await browser.newPage({
      viewport: { width: 940, height: 760 },
      reducedMotion: "reduce",
    });
    await page.route("**/*", (route) => route.abort());
    const render = async (system, theme, replaced) => {
      await page.emulateMedia({ colorScheme: system });
      await page.setContent(
        `<!doctype html><html lang="en" ${theme ? 'data-theme="' + theme + '"' : ""}><body>${sample}<div class="band-dark">${sample}</div></body></html>`,
      );
      await page.addStyleTag({ content: source });
      if (replaced) {
        // remove the original palette first so missing output cannot pass by inheritance
        await page.evaluate(() => {
          function remove(rules) {
            for (const rule of rules) {
              if (rule.cssRules) remove(rule.cssRules);
              if (
                rule.selectorText?.startsWith(":root") ||
                rule.selectorText === ".band-dark"
              ) {
                for (const key of Array.from(rule.style)) {
                  if (key.startsWith("--") || key === "color-scheme")
                    rule.style.removeProperty(key);
                }
              }
            }
          }
          remove(document.styleSheets[0].cssRules);
        });
        await page.addStyleTag({ content: css });
      }
      const values = await page.evaluate(async () => {
        await document.fonts.ready;
        return [
          document.documentElement,
          document.querySelector(".band-dark"),
        ].map((el) => {
          const style = getComputedStyle(el);
          return Object.fromEntries(
            [
              ...Array.from(style).filter((n) => n.startsWith("--")),
              "color-scheme",
            ].map((n) => [n, style.getPropertyValue(n).trim()]),
          );
        });
      });
      return {
        values,
        pixels: await page.screenshot({ animations: "disabled" }),
      };
    };
    for (const system of ["light", "dark"])
      for (const theme of ["", "light", "dark"]) {
        const before = await render(system, theme, false);
        const after = await render(system, theme, true);
        for (const [i, expected] of before.values.entries()) {
          assert.ok(Object.keys(expected).length >= 12);
          for (const [key, value] of Object.entries(expected))
            assert.equal(
              after.values[i][key],
              value,
              `${theme} ${system} ${key}${i}`,
            );
        }
        assert.ok(
          before.pixels.equals(after.pixels),
          `pixel mismatch for ${system} ${theme}`,
        );
        console.log(
          engine.name(),
          system,
          theme || "automatic",
          "root and dark band match including pixels",
        );
      }
    for (const name of Object.keys(tokens.modes)) {
      const {
        values: [props],
      } = await render("light", name, true);
      for (const pair of pairs.filter((pair) => pair.mode === name)) {
        const [a, b] = [pair.foreground, pair.background].map((k) =>
          luminance(props["--" + k]),
        );
        const ratio = (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
        assert.ok(Math.abs(pair.ratio - ratio) < 1e-10 && ratio >= pair.floor);
      }
    }
    console.log(engine.name(), pairs.length, "pairs verified against CSS");
  } finally {
    await browser.close();
  }
}
