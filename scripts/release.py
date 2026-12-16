"""Validate a signed release and distinguish missing versions from registry outages."""

import json
import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path
from urllib.error import HTTPError
from urllib.request import Request, urlopen

API = "https://api.github.com/repos/zacesshq/checks/git"
REGISTRIES = {
    "cargo": "https://crates.io/api/v1/crates/{}/{}",
    "npm": "https://registry.npmjs.org/{}/{}",
    "pypi": "https://pypi.org/pypi/{}/{}/json",
}


def get(url):
    req = Request(url, headers={"User-Agent": "zacesshq/checks release check"})
    with urlopen(req, timeout=30) as response:
        return json.load(response)


def missing(url):
    try:
        get(url)
    except HTTPError as error:
        if error.code != 404:
            raise
        return True
    return False


def manifest(path):
    return tomllib.loads(Path(path).read_text())


def validate(tag, head):
    if not re.fullmatch(r"v[0-9]+\.[0-9]+\.[0-9]+", tag):
        raise ValueError("Expected a version tag")
    ref = get(f"{API}/ref/tags/{tag}")["object"]
    if ref["type"] != "tag":
        raise ValueError("Expected a signed annotated tag")
    signed = get(f"{API}/tags/{ref['sha']}")
    target = signed["object"]
    if (
        not signed["verification"]["verified"]
        or signed["tag"] != tag
        or target["type"] != "commit"
        or target["sha"] != head
    ):
        raise ValueError("The signed tag must point at the checked out commit")
    version = tag[1:]
    root = manifest("Cargo.toml")["workspace"]["package"]["version"]
    if root != version:
        raise ValueError("Workspace version differs from tag")
    for path in [
        *Path("crates").glob("*/Cargo.toml"),
        Path("packages/charts/Cargo.toml"),
    ]:
        package = manifest(path)
        if package["package"]["version"] not in (version, {"workspace": True}):
            raise ValueError(path)
        for dep in package.get("dependencies", {}).values():
            if (
                isinstance(dep, dict)
                and "path" in dep
                and "version" in dep
                and dep["version"] != version
            ):
                raise ValueError(path)
    for path in Path("packages").glob("*/package.json"):
        if json.loads(path.read_text())["version"] != version:
            raise ValueError(path)
    for path in Path("packages").glob("*/pyproject.toml"):
        project = manifest(path)["project"]
        if "version" in project.get("dynamic", []) and path.parent.name == "charts":
            continue
        if project["version"] != version:
            raise ValueError(path)
    # the newest entry sits under Unreleased until the release gives it a dated heading of its own
    newest = re.search(
        r"^###? \[?([0-9]+\.[0-9]+\.[0-9]+)\b",
        Path("CHANGELOG.md").read_text(),
        re.MULTILINE,
    )
    if not newest or newest[1] != version:
        raise ValueError("Expected the version at the top of the changelog")


if __name__ == "__main__":
    tag = os.environ["GITHUB_REF_NAME"]
    if sys.argv[1] == "validate":
        validate(
            tag,
            subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip(),
        )
    else:
        registry, name = sys.argv[1:]
        absent = missing(REGISTRIES[registry].format(name, tag[1:]))
        print(name, "ready" if absent else "already published")
        with open(os.environ["GITHUB_OUTPUT"], "a") as output:
            print(f"publish={str(absent).lower()}", file=output)
