import hashlib
import http.server
import json
import os
import subprocess
import tempfile
import threading
from contextlib import contextmanager
from pathlib import Path
from urllib.request import urlopen

import jsonschema
import yaml

ROOT = Path(__file__).resolve().parents[1]
SCHEMA = ROOT / "target/sarif-schema-2.1.0.json"
URL = "https://raw.githubusercontent.com/oasis-tcs/sarif-spec/d428b42f8d4770c02cad2978d55b17252462eb2b/sarif-2.1/schema/sarif-schema-2.1.0.json"


def run(args, expected=0):
    p = subprocess.run(args, capture_output=True, text=True, check=False)
    assert p.returncode == expected, p.stderr
    return p.stdout


@contextmanager
def preview():
    with http.server.ThreadingHTTPServer(
        ("127.0.0.1", 0), http.server.SimpleHTTPRequestHandler
    ) as server:
        thread = threading.Thread(target=server.serve_forever)
        thread.start()
        try:
            yield f"http://127.0.0.1:{server.server_port}"
        finally:
            server.shutdown()
            thread.join()


def test_schema_and_action(tmp_path):
    if not SCHEMA.exists():
        SCHEMA.parent.mkdir(exist_ok=True)
        SCHEMA.write_bytes(urlopen(URL, timeout=30).read())
    raw = SCHEMA.read_bytes()
    assert (
        hashlib.sha256(raw).hexdigest()
        == "c3b4bb2d6093897483348925aaa73af03b3e3f4bd4ca38cef26dcb4212a2682e"
    )
    validate = jsonschema.Draft4Validator(json.loads(raw)).validate
    run(
        ["cargo", "build", "--locked", "-p", "zacess-contrast", "-p", "zacess-tokengen"]
    )
    contrast = ["target/debug/zacess-contrast", "--sarif"]
    token = [
        "target/debug/zacess-tokengen",
        "#111111",
        "#ffffff",
        "#ffd400",
        "--preset",
        "zacess",
        "--out",
        "target/proof",
    ]
    for cmd, status in [
        (contrast + ["fixtures/zacess.json"], 0),
        (contrast + ["--strict-ansi", "fixtures/zacess.json"], 1),
        (token + ["--sarif"], 0),
        ([*token[:3], "#111111", *token[4:], "--sarif"], 1),
    ]:
        report = json.loads(run(cmd, status))
        validate(report)
        assert any(r["level"] == "error" for r in report["runs"][0]["results"]) == bool(
            status
        )
    steps = yaml.safe_load((ROOT / "action.yml").read_text())["runs"]["steps"]
    assert "upload-sarif@" in steps[1]["uses"] and "inputs.upload" in steps[1]["if"]
    with tempfile.TemporaryDirectory(dir="target") as temp, preview() as url:
        folder = Path(temp).relative_to(ROOT)
        source = folder / "preview page.html"
        source.write_text('<button style="height:22px;width:22px">A</button>')
        config = {
            "contrast": {"files": ["fixtures/zacess.json"], "strict": True},
            "tokens": {"out": "target/proof", "seeds": token[1:4], "preset": "zacess"},
            "lowVision": {"url": url + "/" + str(source), "source": str(source)},
        }
        (ROOT / "target/proof/tokens.css").write_text("changed")
        for selected, bad in [
            (config, True),
            ({"contrast": {"files": ["fixtures/zacess.json"]}}, False),
        ]:
            path = folder / "selection.json"
            path.write_text(json.dumps(selected))
            output = tmp_path / "outputs"
            output.write_text("")
            env = dict(
                os.environ,
                CONFIG_FILE=str(path),
                GITHUB_ACTION_PATH=str(ROOT),
                GITHUB_OUTPUT=str(output),
                RUNNER_TEMP=str(tmp_path),
            )
            subprocess.run(["bash", "-ec", steps[0]["run"]], env=env, check=True)
            values = dict(
                line.split("=", 1) for line in output.read_text().splitlines()
            )
            assert values["failed"] == str(bad).lower()
            log = json.loads(Path(values["sarif"]).read_text())
            validate(log)
            assert len(log["runs"]) == len(selected)
            if bad:
                assert all(
                    any(r["level"] == "error" for r in item["results"])
                    for item in log["runs"]
                )
                assert "%20" in json.dumps(log["runs"][2])
                run(["bash", "-ec", steps[-1]["run"]], 1)
    clean = run(
        [
            "node",
            "--input-type=module",
            "-e",
            "import {sarif} from './packages/low-vision/dist/index.js'; console.log(JSON.stringify(sarif([], 'index.html')))",
        ]
    )
    validate(json.loads(clean))
