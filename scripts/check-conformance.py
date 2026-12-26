"""Dependency-free native conformance check for every ViLok example.

Use from the repository root:
    python3 scripts/check-conformance.py
"""

import pathlib
import subprocess
import sys

root = pathlib.Path(__file__).resolve().parent.parent
binary = root / "target" / "debug" / ("vilok.exe" if sys.platform == "win32" else "vilok")

if not binary.exists():
    raise SystemExit("Build first: cargo build --locked")

examples = sorted((root / "examples").glob("*.vilok"))
failed = []
for example in examples:
    result = subprocess.run(
        [str(binary), "check", str(example)],
        cwd=root,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    if result.returncode != 0:
        failed.append((example.name, result.stderr.strip()))

if failed:
    for name, message in failed:
        print(f"{name}: {message}")
    raise SystemExit(1)

print(f"Native conformance: {len(examples)} examples passed.")
