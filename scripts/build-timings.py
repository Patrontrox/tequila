"""build-timings.py <cargo-timing.html>: what of a `cargo build --timings` took longest, for the log of the release action. Never fails a build."""
import json
import re
import sys

try:
    text = open(sys.argv[1], encoding="utf-8").read()
    units = json.loads(re.search(r"const UNIT_DATA = (\[.*?\n?\]);", text, re.S)[1])
    print(f"{len(units)} parts in {max(u['start'] + u['duration'] for u in units):.0f} s; the longest, and when they began:")
    for u in sorted(units, key=lambda u: -u["duration"])[:15]:
        print(f"  {u['duration']:6.1f} s  at {u['start']:6.1f}  {u['name']} {u.get('target', '').strip()}")
except Exception as e:  # noqa: BLE001
    print(f"no timings: {e!r}")
