#!/usr/bin/env python3
"""Verify the manuscript pins the evidence manifest by SHA-256."""
from hashlib import sha256
from pathlib import Path
import re
import sys

root = Path(__file__).resolve().parent
manifest = root / "SHA256SUMS"
manuscript = root.parent / "sunset-rational.tex"
try:
    source = manuscript.read_text(encoding="utf-8")
    matches = re.findall(r"\\newcommand\{\\EvidenceHash\}\{([0-9a-f]{64})\}", source)
    if len(matches) != 1:
        raise ValueError("expected exactly one EvidenceHash macro containing 64 lowercase hexadecimal digits")
    actual = sha256(manifest.read_bytes()).hexdigest()
    if matches[0] != actual:
        raise ValueError(f"EvidenceHash mismatch: manuscript {matches[0]}, manifest {actual}")
except (OSError, ValueError) as error:
    print(f"verification failed: {error}", file=sys.stderr)
    sys.exit(1)
print(f"EvidenceHash matches verification/SHA256SUMS ({actual})")
