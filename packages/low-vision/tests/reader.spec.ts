import { test, expect } from "@playwright/test";
import { checkLowVision, checkResize, format } from "zacess-low-vision";
import { resolve } from "node:path";
import { writeFile } from "node:fs/promises";

const app = process.env.ZACESS_ROOT ?? resolve("../../../zacess");
for (const state of ["start", "document", "contrast", "narrow", "scrolled"]) {
  test(state, async ({ page }, info) => {
    if (state === "narrow")
      await page.setViewportSize({ width: 375, height: 812 });
    await page.goto("/");
    await page.getByRole("button", { name: "Choose a file" }).waitFor();
    if (state !== "start") {
      await page
        .getByTestId("file-input")
        .setInputFiles(resolve(app, "apps/web/src/test/fixtures/notes.md"));
      await page
        .locator(".zc-view")
        .getByText("Any periodic signal", { exact: false })
        .first()
        .waitFor();
      if (state === "contrast" || state === "scrolled")
        await page
          .getByRole("radiogroup", { name: "Colour theme" })
          .getByRole("radio", { name: /High Contrast Dark/ })
          .click();
    }
    // speech synthesis replaces the loading notice with the voice picker asynchronously
    await expect(
      page.getByText("No voices have loaded yet.", { exact: true }),
    ).toHaveCount(0);
    // Playwright reveals off-screen radios before clicking, so exercise both scroll positions
    if (state === "scrolled") {
      const group = page.getByRole("radiogroup", { name: "Colour theme" });
      const location = () =>
        page.evaluate(() => [
          scrollY,
          document.querySelector(".zc-view #b4")!.getBoundingClientRect().top,
        ]);
      const before = await location();
      expect(before[0]).toBeGreaterThan(0);
      for (const name of ["High Contrast Light", "High Contrast Dark"]) {
        const radio = group.getByRole("radio", { name: new RegExp(name) });
        await expect(radio).toBeInViewport({ ratio: 1 });
        await radio.click();
        await expect(radio).toBeChecked();
        await page.evaluate(
          () =>
            new Promise<void>((r) =>
              requestAnimationFrame(() => requestAnimationFrame(() => r())),
            ),
        );
        expect(await location()).toEqual(before);
      }
    } else await page.evaluate(() => window.scrollTo(0, 0));
    const findings = await (
      state === "scrolled" ? checkResize : checkLowVision
    )(page, {
      strict: true,
      screenshots: info.outputPath("screens"),
    });
    await writeFile(
      info.outputPath("findings.json"),
      JSON.stringify(findings, null, 2),
    );
    for (const finding of findings) {
      if (finding.screenshot)
        await info.attach(finding.rule, {
          path: finding.screenshot,
          contentType: "image/png",
        });
    }
    console.log(info.project.name, state, findings.length);
    expect(findings, format(findings)).toHaveLength(0);
  });
}
