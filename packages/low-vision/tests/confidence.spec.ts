import { test, expect } from "@playwright/test";
import { resolve } from "node:path";
import type { ZacessConfidence } from "zacess-confidence";

test.beforeEach(async ({ page }) => {
  await page.route("http://demo.test/**", (route) => {
    const file = new URL(route.request().url()).pathname;
    if (!["/demo.html", "/confidence.js", "/en-GB.json"].includes(file))
      return route.abort();
    return route.fulfill({ path: resolve("../confidence" + file) });
  });
  await page.goto("http://demo.test/demo.html");
  await expect(page.getByRole("status")).toHaveText("2 words to check");
});

test("marks a mistaken unit and allows keyboard review and threshold changes", async ({
  page,
}) => {
  const marked = page.locator(".zc-uncertain");
  await expect(marked).toHaveCount(2);
  await expect(marked.last()).toHaveText("uncertain: Q?");
  await expect(marked.last().locator("sup")).toHaveAttribute(
    "aria-hidden",
    "true",
  );
  await expect(marked.last()).toHaveCSS("text-decoration-style", "dotted");
  const next = page.getByRole("button", { name: "Next uncertain word" });
  await next.focus();
  await page.keyboard.press("Enter");
  await expect(marked.first()).toBeFocused();
  await next.click();
  await expect(marked.last()).toBeFocused();
  await next.click();
  await expect(marked.first()).toBeFocused();
  await page.getByLabel("Numbers and units (%)").fill("93");
  await expect(next).toBeDisabled();
  await page.getByLabel("Words (%)").fill("85");
  await expect(page.getByRole("status")).toHaveText("2 words to check");
  await expect(marked.last()).toContainText("load");
});

test("preserves a strict numeric floor and treats input as text", async ({
  page,
}) => {
  const result = await page
    .locator("zacess-confidence")
    .evaluate((host: ZacessConfidence) => {
      host.words = ["<img src=x>", "5", "mg", "±", "ready"].map((text, i) => ({
        text,
        left: i * 30,
        top: 1,
        width: 28,
        height: 15,
        confidence: i === 4 ? 0.8 : 0.9,
      }));
      try {
        host.words = [{ ...host.words[0], confidence: 105 }];
        return false;
      } catch {
        return true;
      }
    });
  expect(result).toBe(true);
  await expect(page.locator("img")).toHaveCount(0);
  await expect(page.locator(".zc-uncertain")).toHaveCount(4);
  await expect(page.locator(".zc-uncertain").nth(2)).toHaveAttribute(
    "data-bounds",
    "60 1 28 15",
  );
});

test("keeps labels and targets usable on a narrow high contrast page", async ({
  page,
}) => {
  await page.setViewportSize({ width: 320, height: 720 });
  if (test.info().project.name === "chromium")
    await page.emulateMedia({ forcedColors: "active" });
  await expect(page.locator(".zc-uncertain").first()).toHaveCSS(
    "text-decoration-style",
    "dotted",
  );
  for (const control of await page.locator("input,button").all()) {
    const box = await control.boundingBox();
    expect(box!.height).toBeGreaterThanOrEqual(44);
    expect(box!.width).toBeGreaterThanOrEqual(44);
  }
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth),
  ).toBeLessThanOrEqual(320);
});
