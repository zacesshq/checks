import { prepare } from "./browser.js";
import type { Page } from "@playwright/test";
import { join } from "node:path";
import { mkdir } from "node:fs/promises";

export type Check = "reflow" | "resize" | "spacing" | "targets";
export interface Options {
  strict?: boolean;
  screenshots?: string;
}
export interface Finding {
  check: Check;
  rule: string;
  element: string;
  measurement: string;
  screenshot?: string;
}
async function run(
  page: Page,
  check: Check,
  options: Options = {},
): Promise<Finding[]> {
  const viewport = page.viewportSize();
  if (check === "reflow" && !viewport)
    throw new Error("Reflow needs an emulated Playwright viewport");
  const minimum = options.strict ? 44 : 24;
  const state = await page.evaluateHandle(prepare);
  try {
    if (check === "reflow" && viewport)
      await page.setViewportSize({ ...viewport, width: 320 });
    const rows = await state.evaluate((s, opts) => s.run(opts), {
      check,
      minimum,
    });
    const findings: Finding[] = [];
    for (const { box, element, measurement, rule } of rows) {
      const finding: Finding = {
        check,
        rule,
        element,
        measurement,
      };
      if (options.screenshots) {
        await mkdir(options.screenshots, { recursive: true });
        const path = join(
          options.screenshots,
          check + "-" + (findings.length + 1) + ".png",
        );
        await page
          .screenshot({
            path,
            clip: box,
            fullPage: true,
            animations: "disabled",
          })
          .catch(() => page.screenshot({ path, animations: "disabled" }));
        finding.screenshot = path;
      }
      findings.push(finding);
    }
    return findings;
  } finally {
    try {
      if (check === "reflow" && viewport) await page.setViewportSize(viewport);
      await state.evaluate((s, c) => s.reset(c), check);
    } finally {
      await state.dispose();
    }
  }
}

export const checkReflow = (page: Page, options?: Options) =>
  run(page, "reflow", options);
export const checkResize = (page: Page, options?: Options) =>
  run(page, "resize", options);
export const checkTextSpacing = (page: Page, options?: Options) =>
  run(page, "spacing", options);
export const checkTargets = (page: Page, options?: Options) =>
  run(page, "targets", options);

export async function checkLowVision(page: Page, options?: Options) {
  const findings: Finding[] = [];
  for (const check of [
    checkReflow,
    checkResize,
    checkTextSpacing,
    checkTargets,
  ])
    findings.push(...(await check(page, options)));
  return findings;
}

export function format(findings: Finding[]) {
  return findings
    .map((f) =>
      [f.rule, f.check, f.element, f.measurement, f.screenshot]
        .filter(Boolean)
        .join(" | "),
    )
    .join("\n");
}

export { sarif } from "./sarif.js";
