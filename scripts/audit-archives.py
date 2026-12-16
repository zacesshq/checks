"""Check release archives before allowing a registry upload."""

import sys
import tarfile
import zipfile
from pathlib import Path, PurePosixPath


def check(name, data):
    path = PurePosixPath(name)
    forbidden = {"fixtures", "test-results", "tests", "__pycache__", "node_modules"}
    if path.is_absolute() or ".." in path.parts or forbidden.intersection(path.parts):
        raise ValueError(f"Unexpected archive entry {name}")
    if path.suffix in {".pyc", ".log"}:
        raise ValueError(f"Build output in {name}")
    for prefix in (
        b"/Users/",
        b"/home/runner/",
        b"/private/",
        b"file:///",
        b"C:\\Users\\",
        str(Path.cwd()).encode(),
    ):
        if prefix in data:
            raise ValueError(f"Local path in {name}")


for argument in sys.argv[1:]:
    file = Path(argument)
    names = []
    if file.suffix == ".whl":
        with zipfile.ZipFile(file) as wheel:
            for name in wheel.namelist():
                names.append(name)
                check(name, wheel.read(name))
    else:
        with tarfile.open(file) as archive:
            for member in archive:
                if member.isdir():
                    continue
                if not member.isfile():
                    raise ValueError(member.name)
                names.append(member.name)
                check(member.name, archive.extractfile(member).read())
    for required in ["LICENSE", "NOTICE"]:
        if not any(name.endswith("/" + required) for name in names):
            raise ValueError(f"Missing {required} in {file.name}")
    print(file.name, len(names), "entries checked")
