import { test } from "@playwright/test";
import { expect } from "zacess-low-vision/matchers";
import {
  checkLowVision,
  checkReflow,
  checkResize,
  checkTargets,
  checkTextSpacing,
} from "zacess-low-vision";
import { stat } from "node:fs/promises";

test("flags both edges at 320 and restores the viewport", async ({ page }) => {
  await page.setContent(
    '<div id="wide" style="width:500px">Text</div><div id="left" style="position:absolute;left:-32px">Label</div>',
  );
  const original = page.viewportSize();
  const results = await checkReflow(page);
  expect(results.map((r) => r.element)).toEqual(
    expect.arrayContaining(["#left", "#wide"]),
  );
  expect(page.viewportSize()).toEqual(original);
});

test("measures controls added at the narrow breakpoint", async ({ page }) => {
  await page.setContent(`<main></main><script>
    const narrow = matchMedia("(max-width: 340px)");
    narrow.addEventListener("change", () => {
      document.querySelector("main").innerHTML = narrow.matches
        ? '<button id="menu" style="position:fixed;left:310px;width:80px">Menu</button>'
        : "";
    });
  </script>`);
  const findings = await checkReflow(page);
  expect(findings.map((f) => f.element)).toContain("#menu");
  await expect(page.locator("#menu")).toHaveCount(0);
});

test("doubles even fixed pixel text once and restores author styles", async ({
  page,
}, info) => {
  await page.setContent(
    '<div id="fixed" style="font-size:16px;line-height:1.2;height:22px;overflow:hidden">Fixed</div>',
  );
  const html = await page.content();
  const results = await checkResize(page, {
    screenshots: info.outputPath("proof"),
  });
  expect(results).toHaveLength(1);
  expect(results[0]).toMatchObject({ element: "#fixed", rule: "1.4.4" });
  expect((await stat(results[0].screenshot!)).size).toBeGreaterThan(0);
  expect(await page.content()).toBe(html);
});

test("detects overlaps and newly hidden labels", async ({ page }) => {
  await page.setContent(`<style>.box{font:16px monospace;position:absolute}#second{left:95px}
  main{container-type:inline-size;width:150px;font-size:16px}@container(max-width: 8em){#lost{display:none}}</style>
  <main><span id="lost">Menu</span></main><span class="box">Letters</span><span class="box" id="second">Word</span>`);
  const results = await checkResize(page);
  expect(results.some((f) => f.measurement.includes("overlap"))).toBe(true);
  expect(
    results.some(
      (f) => f.element === "#lost" && f.measurement.includes("hidden"),
    ),
  ).toBe(true);
});

test("applies line, paragraph, word and letter spacing", async ({ page }) => {
  await page.setContent(`<style>div{font:20px/1 monospace;overflow:hidden;width:400px}p{margin:0}</style>
  <div id="paragraph" style="height:65px"><p>One</p><p>Two</p></div>
  <div id="line" style="height:23px">Label</div>
  <div id="width" style="width:64px;white-space:nowrap;overflow-y:visible">a b c</div>`);
  // the generic monospace font differs between systems, so the box is sized to its own text and
  // only the added spacing can overflow it. A tall font already overflows a 1.0 line height,
  // which would count as clipping before the spacing and hide the finding, so only width clips
  await page.$eval("#width", (el) => {
    const box = el as HTMLElement;
    box.style.width = "max-content";
    box.style.width = `${Math.ceil(box.getBoundingClientRect().width) + 2}px`;
  });
  expect((await checkTextSpacing(page)).map((f) => f.element)).toEqual(
    expect.arrayContaining(["#line", "#paragraph", "#width"]),
  );
});

test("reports undersized targets with the selected threshold", async ({
  page,
}) => {
  await page.setContent(
    '<button style="width:24px;height:24px">A</button><button style="width:44px;height:23px">B</button>',
  );
  expect(await checkTargets(page)).toHaveLength(1);
  expect(await checkTargets(page, { strict: true })).toHaveLength(2);
});

test("leaves a readable page intact including a scrollable table", async ({
  page,
}) => {
  await page.setContent(
    '<p>Words wrap here</p><div style="overflow:auto"><table style="width:900px"><tr><td>Cell</td></tr></table></div><button style="min-height:44px;min-width:44px">Save</button>',
  );
  await expect(page).toReflow();
  await expect(page).toResizeText();
  await expect(page).toAllowTextSpacing();
  await expect(page).toMeetTargetSize({ strict: true });
  expect(await checkLowVision(page, { strict: true })).toEqual([]);
});

for (const position of ["sticky", "fixed"]) {
  test(
    position + " bars can cover prose but cannot hide focus",
    async ({ page }) => {
      await page.setContent(
        `<style>body{margin:0}header{position:${position};background:white;z-index:2;top:0;width:100%;height:90px}button{position:absolute;left:0;top:10px;height:44px;width:180px}p{position:absolute;left:240px;top:26px;margin:0}</style><header>Options</header><p>Read this</p><button>Next</button>`,
      );
      expect(await checkResize(page)).toEqual([]);
      await page.locator("button").focus();
      const results = await checkResize(page);
      expect(results.map((f) => f.rule)).toEqual(["2.4.11"]);
      await page.locator("button").evaluate((el) => (el.style.top = "60px"));
      expect(await checkResize(page)).toEqual([]);
    },
  );
}
test("counts the union of bar heights once and allows one third", async ({
  page,
}) => {
  await page.setViewportSize({ width: 900, height: 600 });
  await page.setContent(
    '<header style="position:fixed;top:0;height:5em;width:100%;font-size:20px">One</header><footer style="position:fixed;top:0;height:5em;width:100%;font-size:20px">Two</footer>',
  );
  expect(await checkResize(page)).toEqual([]);
  await page.locator("footer").evaluate((el) => (el.style.top = "1px"));
  expect(await checkResize(page)).toMatchObject([{ rule: "bar-height" }]);
});

test("keeps a focus warning when the enlarged layout unpins a bar", async ({
  page,
}) => {
  await page.setContent(`<style>body{margin:0}main{container-type:inline-size;width:140px;font-size:16px}
 header{position:fixed;z-index:1;top:0;width:100%;height:80px;background:white}
 @container(max-width:6em){header{position:static}}</style>
 <main><header></header><button>Read</button></main>`);
  await page.locator("button").focus();
  expect(await checkResize(page)).toMatchObject([
    {
      rule: "2.4.11",
      measurement: expect.stringContaining("before enlargement"),
    },
  ]);
});

test("matches the pytest target report", async ({ page }) => {
  await page.setContent(
    '<button id="other" style="width:30px;height:30px">B</button>',
  );
  expect(await checkTargets(page, { strict: true })).toEqual([
    {
      rule: "2.5.8",
      check: "targets",
      element: "#other",
      measurement: "target 30.0 x 30.0 px, minimum 44 px",
    },
  ]);
});
