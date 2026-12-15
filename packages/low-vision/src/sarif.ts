import type { Finding } from "./index.js";

// a selector identifies the rendered control, not a guessed line in a template
export function sarif(findings: Finding[], source: string) {
  const uri = source
    .replaceAll("\\", "/")
    .replace(/^\.\//, "")
    .split("/")
    .map(encodeURIComponent)
    .join("/");
  const rules = [...new Set(findings.map((f) => f.rule))].map((id) => ({ id }));
  return {
    $schema:
      "https://docs.oasis-open.org/sarif/sarif/v2.1.0/errata01/os/schemas/sarif-schema-2.1.0.json",
    version: "2.1.0",
    runs: [
      {
        tool: { driver: { name: "zacess-low-vision", rules } },
        results: findings.map((f) => ({
          ruleId: f.rule,
          level: "error",
          message: { text: [f.check, f.element, f.measurement].join(" | ") },
          locations: [{ physicalLocation: { artifactLocation: { uri } } }],
        })),
      },
    ],
  };
}
