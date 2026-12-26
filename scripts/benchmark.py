"""Dependency-free median wall-time benchmark for the native CLI.

Use from the repository root:
    cargo build --locked --release
    python3 scripts/benchmark.py
"""

import pathlib
import statistics
import subprocess
import sys
import tempfile
import time

root = pathlib.Path(__file__).resolve().parent.parent
binary = root / "target" / "release" / ("vilok.exe" if sys.platform == "win32" else "vilok")
if not binary.exists():
    raise SystemExit("Build first: cargo build --locked --release")

with tempfile.TemporaryDirectory(prefix="vilok-benchmark-") as directory:
    program = pathlib.Path(directory) / "benchmark.vilok"
    program.write_text(
        'set total to 0\nrepeat 1000 times\nset total to total + 1\nend repeat\nshow total\n',
        encoding="utf-8",
    )
    runs = []
    for _ in range(25):
        started = time.perf_counter()
        result = subprocess.run(
            [str(binary), "run", str(program)],
            cwd=root,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        elapsed = time.perf_counter() - started
        if result.returncode != 0:
            raise SystemExit("Benchmark program failed")
        runs.append(elapsed)

print(f"25 native runs: median={statistics.median(runs) * 1000:.3f} ms")
