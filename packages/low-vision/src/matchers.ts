import { expect as base, type Page } from "@playwright/test";
import {
  checkReflow,
  checkResize,
  checkTextSpacing,
  checkTargets,
  format,
  type Options,
} from "./index.js";

function matcher(check: typeof checkReflow) {
  return async (page: Page, options?: Options) => {
    const findings = await check(page, options);
    return {
      pass: !findings.length,
      message: () => format(findings) || "No low vision findings",
    };
  };
}
export const expect = base.extend({
  toReflow: matcher(checkReflow),
  toResizeText: matcher(checkResize),
  toAllowTextSpacing: matcher(checkTextSpacing),
  toMeetTargetSize: matcher(checkTargets),
});
