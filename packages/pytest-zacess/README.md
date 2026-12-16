# pytest-zacess

Install with `python -m pip install pytest-zacess`.
Use the low_vision fixture on a synchronous Playwright page. Build the shared browser
code once from the checks workspace before installing the plugin into a virtual
environment. A packaged wheel already contains the code and needs no Node runtime.

```sh
npm ci --ignore-scripts
npm run build
python -m pip install './packages/pytest-zacess[test]'
python -m playwright install chromium webkit
python -m pytest packages/pytest-zacess/tests --browser chromium --browser webkit
```

```python
def test_home(page, low_vision):
    page.goto("/")
    low_vision.check(page, strict=True)
```

Use `reflow`, `resize`, `text_spacing` or `targets` to run one check. The TypeScript
names work too. Focus the control of interest before calling resize. The default
target floor is 24 CSS pixels. We use strict mode for 44 pixels on Zacess sites.

A finding fails the test and includes the rule, check, selector and measurement.
The list in `low_vision.findings` can be serialised as JSON. Pass a directory as
`screenshots=tmp_path` to save local images. Use synthetic pages for screenshots.

## Acknowledging a known finding

We require a rule, an exact element selector and a reason. Other findings still fail
the test. The reason appears in the test report section for the matched finding.

```python
import pytest


@pytest.mark.zacess_skip(rule="2.5.8", element="#compact", reason="Legacy list action")
def test_list(page, low_vision):
    page.goto("/list")
    low_vision.targets(page, strict=True)
```

See the [browser checks](https://github.com/zacesshq/checks/blob/main/packages/low-vision/README.md) for measurement limits.
