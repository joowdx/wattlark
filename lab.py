#!/usr/bin/env python3
"""Run a wattlark bench tool from labs/ (the Python profiling lab).

    python3 lab.py dashboard [args]   live dashboard and session recorder (http://localhost:8710)
    python3 lab.py monitor [args]     print plug readings in the terminal
    python3 lab.py cycles [args]      detect washer cycles in stored samples (--reanalyze)
    python3 lab.py lan-check [host]   check this Python can reach the plug on the LAN

Standard library only; the tools run in labs/'s own uv environment.
"""

import os
import shutil
import sys
from pathlib import Path

LABS = Path(__file__).resolve().parent / "labs"
TOOLS = {
    "dashboard": "dashboard.py",
    "monitor": "monitor.py",
    "cycles": "cycles.py",
    "lan-check": "lan_check.py",
}


def main() -> None:
    if len(sys.argv) < 2 or sys.argv[1] not in TOOLS:
        sys.exit(__doc__)
    uv = shutil.which("uv")
    if not uv:
        sys.exit("uv is required: https://docs.astral.sh/uv/")
    script = LABS / TOOLS[sys.argv[1]]
    os.execv(uv, [uv, "run", "--project", str(LABS), str(script), *sys.argv[2:]])


if __name__ == "__main__":
    main()
