from importlib.resources import files
from pathlib import Path

import pytest
from playwright.sync_api import Error, Page

BUNDLE = files("pytest_zacess").joinpath("browser.js").read_text(encoding="utf-8")
Finding = dict[str, str]


def pytest_configure(config: pytest.Config) -> None:
    config.addinivalue_line(
        "markers",
        "zacess_skip(rule, element, reason): acknowledge one known low vision finding",
    )


class LowVision:
    def __init__(self, request: pytest.FixtureRequest):
        self.known: dict[tuple[str, str], str] = {}
        self.node = request.node
        self.findings: list[Finding] = []
        for mark in self.node.iter_markers("zacess_skip"):
            values = [mark.kwargs.get(k) for k in ("rule", "element", "reason")]
            if mark.args or not all(isinstance(v, str) and v.strip() for v in values):
                raise pytest.UsageError(
                    "zacess_skip requires rule=, element= and a non-empty reason="
                )
            self.known[values[0], values[1]] = values[2]

    def _run(
        self,
        page: Page,
        checks: tuple[str, ...],
        *,
        strict: bool = False,
        screenshots: Path | None = None,
    ) -> list[Finding]:
        self.findings = []
        for check in checks:
            viewport = page.viewport_size
            if check == "reflow" and not viewport:
                raise ValueError("Reflow needs an emulated Playwright viewport")
            state = page.evaluate_handle(BUNDLE)
            try:
                if check == "reflow" and viewport:
                    page.set_viewport_size({"width": 320, "height": viewport["height"]})
                rows = state.evaluate(
                    "(s,opts)=>s.run(opts)",
                    {"check": check, "minimum": 44 if strict else 24},
                )
                for index, row in enumerate(rows, 1):
                    clip = row.pop("box")
                    finding = {"check": check, **row}
                    if screenshots is not None:
                        screenshots.mkdir(parents=True, exist_ok=True)
                        dest = screenshots / f"{check}-{index}.png"
                        try:
                            page.screenshot(
                                path=dest,
                                clip=clip,
                                full_page=True,
                                animations="disabled",
                            )
                        except Error:
                            page.screenshot(path=dest, animations="disabled")
                        finding["screenshot"] = str(dest)
                    key = finding["rule"], finding["element"]
                    if key in self.known:
                        self.node.add_report_section(
                            "call", "Zacess known finding", f"{key}: {self.known[key]}"
                        )
                    else:
                        self.findings.append(finding)
            finally:
                try:
                    if check == "reflow" and viewport:
                        page.set_viewport_size(viewport)
                    state.evaluate("(s,c)=>s.reset(c)", check)
                finally:
                    state.dispose()
        if self.findings:
            pytest.fail(
                "\n".join(
                    " | ".join(
                        f[k]
                        for k in (
                            "rule",
                            "check",
                            "element",
                            "measurement",
                            "screenshot",
                        )
                        if k in f
                    )
                    for f in self.findings
                ),
                pytrace=False,
            )
        return self.findings

    def check(
        self, page: Page, *, strict: bool = False, screenshots: Path | None = None
    ) -> list[Finding]:
        return self._run(
            page,
            ("reflow", "resize", "spacing", "targets"),
            strict=strict,
            screenshots=screenshots,
        )

    def reflow(self, page: Page, *, screenshots: Path | None = None) -> list[Finding]:
        return self._run(page, ("reflow",), screenshots=screenshots)

    def resize(self, page: Page, *, screenshots: Path | None = None) -> list[Finding]:
        return self._run(page, ("resize",), screenshots=screenshots)

    def text_spacing(
        self, page: Page, *, screenshots: Path | None = None
    ) -> list[Finding]:
        return self._run(page, ("spacing",), screenshots=screenshots)

    def targets(
        self, page: Page, *, strict: bool = False, screenshots: Path | None = None
    ) -> list[Finding]:
        return self._run(page, ("targets",), strict=strict, screenshots=screenshots)

    checkLowVision = check
    checkReflow = reflow
    checkResize = resize
    checkTextSpacing = text_spacing
    checkTargets = targets
    spacing = text_spacing


@pytest.fixture
def low_vision(request: pytest.FixtureRequest) -> LowVision:
    return LowVision(request)
