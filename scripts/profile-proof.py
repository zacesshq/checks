import subprocess
import sys
from pathlib import Path
from shutil import copy2, copytree
from tempfile import TemporaryDirectory

source = Path(sys.argv[1]).resolve()
library = Path("crates/terminal").resolve()


def capture(root):
    subprocess.run(["cargo", "build", "--quiet", "--bin", "zprf"], cwd=root, check=True)
    observations = []
    for file in sorted(root.glob("profiles/*.toml")):
        for flags in ([], ["--verbose"], ["--no-derive"]):
            result = subprocess.run(
                ["target/debug/zprf", "check", *flags, str(file.relative_to(root))],
                cwd=root,
                capture_output=True,
                check=False,
            )
            observations.append((result.returncode, result.stdout, result.stderr))
    assert observations and any(b"pass " in output for _, output, _ in observations)
    return observations


with TemporaryDirectory() as location:
    root = Path(location)
    for folder in ["src", "templates", "profiles", "spec"]:
        copytree(source / folder, root / folder)
    for name in ["Cargo.toml", "Cargo.lock"]:
        copy2(source / name, root / name)
    before = capture(root)
    manifest = root / "Cargo.toml"
    manifest.write_text(
        manifest.read_text().replace(
            "[dependencies]",
            f'[dependencies]\nzacess-terminal = {{ path = "{library}" }}',
        )
    )
    main = root / "src/main.rs"
    original = 'if ok { "pass" } else { "FAIL" }'
    assert original in main.read_text()
    main.write_text(
        main.read_text().replace(
            original,
            "zacess_terminal::Output::detect(&std::io::stdout(), None).profile_result(ok)",
        )
    )
    assert capture(root) == before
    print(len(before), "Profile checks matched stdout, stderr and exit status")
