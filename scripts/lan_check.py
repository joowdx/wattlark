"""Check that this Python can open a TCP connection to the plug (macOS Local Network permission)."""

import os
import socket
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
from monitor import ROOT, load_dotenv  # noqa: E402

load_dotenv(ROOT / ".env")
host = sys.argv[1] if len(sys.argv) > 1 else os.environ.get("TAPO_HOST")
s = socket.socket()
s.settimeout(3)
try:
    s.connect((host, 80))
    print(f"OK: {sys.executable} can reach {host}:80")
except OSError as e:
    print(f"BLOCKED: {sys.executable} -> {host}:80: {e}")
    sys.exit(1)
