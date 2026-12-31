#!/usr/bin/env python3
"""The tiles a unit sees: the calls of 0x5711c9 (a tile is explored) from the sweep of the unit refresh 0x41f704 in the unpatched civ2.bak (1.1).

The small worlds of `tools/refresh_check.py`, with one unit of any domain and flags. A line: width, height, flat, domain, flags, x, y, the ocean tiles as 1, and
the stored indices of the tiles seen.

  python3 tools/sight_check.py --write | --check
"""
import hashlib
import json
import os
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import refresh_check as refresh  # noqa: E402

EVIDENCE = Path(__file__).resolve().parent.parent / "docs/evidence"
VECTORS, REPORT = EVIDENCE / "sight-vectors.txt", EVIDENCE / "sight.json"
EXPLORED, SWEEP, COUNT = 0x5711C9, 0x41FA22, 600


class Original(refresh.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.seen = []
        self.cpu.hook_add(UC_HOOK_CODE, self._explored, begin=EXPLORED, end=EXPLORED)

    def _explored(self, cpu, *_):
        back, x, y = struct.unpack("<Iii", cpu.mem_read(cpu.reg_read(self.sp), 12))
        if back == SWEEP:
            self.seen.append((x, y))


def build():
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    original, lines, far = Original(binary), [], 0
    for number in range(COUNT):
        c = refresh.random_case(7000 + 13 * number)
        unit = c["units"][c["slot"]]
        kind = c["types"][unit["type"]]
        kind["domain"], kind["flags"] = number % 3, kind["flags"] & ~1 | int(number % 4 != 0)
        original.seen = []
        original.run_case(c)
        half = c["w"] // 2
        tiles = sorted({y * half + x // 2 for x, y in original.seen})
        far += len(tiles) > 9
        ocean = "".join(str(int(t[0] & 15 == 10)) for t in c["tiles"])
        lines.append(f"{c['w']} {c['h']} {c['flat']} {kind['domain']} {kind['flags']:x} {unit['x']} {unit['y']} {ocean} {','.join(map(str, tiles))}")
    text = "# tools/sight_check.py: width height flat domain flags x y ocean seen\n" + "\n".join(lines) + "\n"
    report = {"probe": "tools/sight_check.py", "edition": "ToT 1.1 (civ2.bak, unpatched)", "source": "native probe", "routine": "0x41f8a7..0x41fa2a",
              "binary_sha256": hashlib.sha256(binary).hexdigest(), "contexts": COUNT, "more_than_nine_tiles": far,
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    return text, json.dumps(report, indent=2) + "\n"


def main():
    text, report = build()
    if "--write" in sys.argv[1:]:
        VECTORS.write_text(text)
        REPORT.write_text(report)
    same = VECTORS.read_text() == text and REPORT.read_text() == report
    print("ok" if same else "FAIL")
    return 0 if same else 1


if __name__ == "__main__":
    sys.exit(main())
