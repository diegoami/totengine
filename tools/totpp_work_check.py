#!/usr/bin/env python3
"""Work on ToTPP's sixteen grounds: the human job command and the per-turn progress of `tools/terrain_work_check.py`, with
the library's own patch for more grounds in place.

`tools/totpp_library.py` maps TOTPP.dll (0.18.4) beside the unpatched civ2.bak; its start-up and its installer move the
tables of the grounds, and the table of this probe is written where they lie then: sixteen rows of our own, drawn, in the
loader's layout, in which every column names any of the sixteen grounds, "no" or "yes". Everything else is as in the other
probe. The names of the columns are not run here: which name is which ground is the order of the library's own list at
0x10037450 (static).

A ground whose column for transformation says "no" is left out, but for the sea, which refuses the command: natively the
command is taken all the same, and the -1 is put into the tile, which makes it ground 15 whatever it was (seen here).
"""

import argparse
import hashlib
import json
import os
import random
import struct
from pathlib import Path

import terrain_work_check as work
import totpp_library as totpp

GROUNDS = 16
NAMES = "Drt Pln Grs For Hil Mou Tun Gla Swa Jun Oce Bbb Ccc Ddd Eee Fff".split()


def table(rng):
    rows = []
    for ground in range(GROUNDS):
        result = lambda: rng.choice([-1, -1, -2, -2] + [g for g in range(GROUNDS) if g != ground])
        row = bytearray(24)
        row[0], row[1] = rng.randrange(1, 4), 2
        row[5], row[6], row[7] = (r & 0xFF for r in (-1 if ground == 10 else rng.randrange(GROUNDS), result(), result()))
        row[0xA], row[0xB] = rng.randrange(1, 9), rng.randrange(1, 9)
        row[0xE] = 0xFF
        rows.append(bytes(row))
    return rows


class Patched(work.Original):
    library = None

    def __init__(self, binary, terrain, cosmic):
        super().__init__(binary, terrain[:11], cosmic)
        library = totpp.Library(self, self.library, [])
        library.call(totpp.GROUNDS_BEGIN)
        assert library.call(totpp.GROUNDS, totpp.CONFIG) == 1
        self.cpu.mem_write(totpp.GROUND_COUNTS, struct.pack("<4i", *[GROUNDS] * 4))
        for i, row in enumerate(terrain):
            self.cpu.mem_write(totpp.GROUND_TABLE + 24 * i + 8, row[:16])
        self.cpu.ctl_flush_tb()


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--vectors", type=Path)
    parser.add_argument("--report", type=Path)
    parser.add_argument("--cases", type=int, default=160, help="job cases per job")
    args = parser.parse_args()
    home = Path(os.environ["CIVTOT_HOME"])
    binary, Patched.library = (home / "civ2.bak").read_bytes(), totpp.read(home)
    terrain = table(random.Random(2147483648))
    work.Original, work.TERRAIN_IDS = Patched, GROUNDS
    cosmic = [3, 2, 2, 10, 10, 1, 2, 7, 14, 8, 12, 10, 20]
    lines = work.run(binary, terrain, cosmic, args.cases)
    rows = " ".join(",".join(str(struct.unpack("b", row[k:k + 1])[0]) for k in (0, 5, 6, 7, 0xA, 0xB)) for row in terrain)
    text = (f"# terrain-table move,transform,irrigation,mine,irrigation_turns,mine_turns: {rows} transform_base {cosmic[12]}\n"
            + "# fields as in terrain-work-vectors.txt; grounds 11 to 15 are " + " ".join(NAMES[11:]) + "\n" + "\n".join(lines) + "\n")
    if args.vectors:
        args.vectors.write_text(text)
    report = {"binary_sha256": hashlib.sha256(binary).hexdigest(), "library_sha256": totpp.SHA256, "cases": len(lines),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(), "scope": __doc__.strip()}
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in ("cases", "vectors_sha256")}))


if __name__ == "__main__":
    main()
