from unittest.mock import patch
from urllib.error import HTTPError

import pytest

from scripts import release


def test_guard():
    with patch.object(release, "get", return_value={}):
        assert not release.missing("registry")
    for status in (404, 403, 500):
        with patch.object(
            release, "get", side_effect=HTTPError("registry", status, "", {}, None)
        ):
            if status == 404:
                assert release.missing("registry")
            else:
                with pytest.raises(HTTPError):
                    release.missing("registry")


def test_release():
    tag = "v" + release.manifest("Cargo.toml")["workspace"]["package"]["version"]
    ref = {"object": {"sha": "tag", "type": "tag"}}
    signed = {
        "verification": {"verified": True},
        "tag": tag,
        "object": {"sha": "commit", "type": "commit"},
    }
    with patch.object(release, "get", side_effect=[ref, signed]):
        release.validate(tag, "commit")
    with (
        patch.object(release, "get", side_effect=[ref, signed]),
        pytest.raises(ValueError),
    ):
        release.validate(tag, "other")
    original = release.Path.read_text

    def changelog(text):
        def read(path):
            return text if path.name == "CHANGELOG.md" else original(path)

        return patch.object(release.Path, "read_text", read)

    dated = (
        f"## [Unreleased]\n\n## [{tag[1:]}] - 2026-12-16\n\n## [0.0.1] - 2026-12-01\n"
    )
    with patch.object(release, "get", side_effect=[ref, signed]), changelog(dated):
        release.validate(tag, "commit")
    with (
        patch.object(release, "get", side_effect=[ref, signed]),
        changelog("## Unreleased\n### 0.0.0\n"),
        pytest.raises(ValueError, match="changelog"),
    ):
        release.validate(tag, "commit")
    signed["verification"]["verified"] = False
    with (
        patch.object(release, "get", side_effect=[ref, signed]),
        pytest.raises(ValueError),
    ):
        release.validate(tag, "commit")
