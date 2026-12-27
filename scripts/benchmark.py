"""Compares builds of mdl: python scripts/benchmark.py old/mdl.exe new/mdl.exe

The builds take turns, the best of three runs counts, and the time that an
empty program takes is subtracted.
"""

import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROUNDS = 3
NUMBERS = 200_000
PROGRAMS = Path(__file__).parent.parent / "tests" / "benchmarks"


def seconds(build, program, text):
    start = time.perf_counter()
    subprocess.run(
        [build, str(program)], input=text, stdout=subprocess.DEVNULL, check=True
    )
    return time.perf_counter() - start


def best(builds, program, text):
    runs = [[seconds(b, program, text) for b in builds] for _ in range(ROUNDS)]
    return [min(column) for column in zip(*runs)]


def main():
    builds = [str(Path(build).resolve()) for build in sys.argv[1:]]
    if not builds:
        sys.exit(__doc__)
    text = "\n".join(map(str, [NUMBERS, *range(NUMBERS)])).encode()
    with tempfile.TemporaryDirectory() as folder:
        empty = Path(folder) / "empty.mdlg"
        empty.write_text("tuliskon 1\n")
        idle = best(builds, empty, b"")
    for program in sorted(PROGRAMS.glob("*.mdlg")):
        times = [t - i for t, i in zip(best(builds, program, text), idle)]
        cells = [f"{t * 1000:7.0f} ms ({times[0] / t:4.2f}x)" for t in times]
        print(f"{program.stem:10}", *cells)


if __name__ == "__main__":
    main()
