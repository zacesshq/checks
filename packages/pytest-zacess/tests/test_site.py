from threading import Thread

import pytest
from flask import Flask
from werkzeug.serving import make_server


@pytest.fixture(scope="session")
def site():
    app = Flask(__name__)

    @app.route("/")
    def index():
        return """<!doctype html><html lang="en"><title>Reading list</title>
        <style>body{background:white;color:#111}button{min-height:44px;min-width:44px}</style>
        <main><h1>Reading list</h1><p>Chapter one is ready to read.</p>
        <button>Read</button></main></html>"""

    with make_server("127.0.0.1", 0, app) as server:
        worker = Thread(target=server.serve_forever)
        worker.start()
        try:
            yield f"http://127.0.0.1:{server.server_port}/"
        finally:
            server.shutdown()
            worker.join()


def test_flask(page, low_vision, site):
    page.goto(site)
    before = page.content()
    low_vision.check(page, strict=True)
    low_vision.reflow(page)
    low_vision.resize(page)
    low_vision.text_spacing(page)
    assert page.content() == before


@pytest.mark.parametrize(
    "check,rule,css",
    [
        ("reflow", "1.4.10", "width:500px"),
        ("resize", "1.4.4", "font:16px/1 monospace;height:21px;overflow:hidden"),
        ("spacing", "1.4.12", "font:16px/1 monospace;height:21px;overflow:hidden"),
    ],
)
def test_failure(page, low_vision, check, rule, css, tmp_path):
    page.set_content(f'<div id="bad" style="{css}">Label</div>')
    before = page.content(), page.viewport_size
    with pytest.raises(pytest.fail.Exception, match=rule):
        getattr(low_vision, check)(page, screenshots=tmp_path)
    assert (page.content(), page.viewport_size) == before
    assert any(f["element"] == "#bad" for f in low_vision.findings)
    assert (tmp_path / f"{check}-1.png").stat().st_size


@pytest.mark.zacess_skip(
    rule="2.5.8", element="#small", reason="Existing compact action"
)
def test_only_matching_finding_is_skipped(page, low_vision):
    page.set_content(
        '<style>button{width:30px;height:30px}</style><button id="small">A</button>'
    )
    low_vision.targets(page, strict=True)
    page.evaluate(
        "document.body.insertAdjacentHTML('beforeend','<button id=other>B</button>')"
    )
    with pytest.raises(pytest.fail.Exception, match="#other"):
        low_vision.checkTargets(page, strict=True)
    assert low_vision.findings == [
        {
            "rule": "2.5.8",
            "check": "targets",
            "element": "#other",
            "measurement": "target 30.0 x 30.0 px, minimum 44 px",
        }
    ]
