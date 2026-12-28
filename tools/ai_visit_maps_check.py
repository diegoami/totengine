#!/usr/bin/env python3
"""Hold whole unit visits of `original-units-1` games of Midgard, on all its four maps, against the unpatched ToT unit loop.

The Rust test watches three games of 120 turns, from the plans the scenario's file holds, with its events. It keeps the
world before every visit that the 21st run cut off or in which the unit went to another map, and before one other visit for each game, map, unit role and span of
four turns. The comparison is that of tools/ai_visit_live_check.py. The original gets the tiles, the terrain tables, the
seed and what is known of all four maps, the links and the transporters, makes each unit's map the current one itself
(0x56e2c3, without its loading of pictures) and sends units across by its own 0x571fa0. The coarse maps of the land and
the sea are its own, built for every map (0x523e40).

The word 0x5f471c, from which maps
a type builds a transporter, is there since 2026-12-28; the visits before could begin none.

The file's units and cities stand on ground that belongs to nobody. There the original sees no zone of control and no
city; the engine goes by the units and the cities themselves. `with_owned_ground` are three games more in which only
those tiles were given their owners at the start.

A row is written as the engine has it: 1024 for each map before it, for units, destinations and notes.
"""

import argparse
import json
import os
import struct
import subprocess
import sys
import tempfile
from collections import Counter
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import ai_visit_live_check as live
import sea_transport_check as sea
from unicorn import UC_HOOK_CODE

land = live.land
EVIDENCE = land.EVIDENCE / "ai-visit-maps.json"
VECTORS = land.EVIDENCE / "ai-visit-maps-vectors.txt"
REPLAYED = 64          # turns of the first game that the Rust test plays again, and some
SEEDS = (3, 4, 5)
APART, MAPS = 1024, 4
EXTRA, REGION_AT = 0x900000, 0xA00000
CURRENT, TILE_TABLE, REGION_TABLES = 0x6762F8, 0x6762E8, (0x674EA8, 0x672850, 0x678F28)
PICTURES, PICTURES_END, REDRAW_MAP, CROSS = 0x56E76E, 0x56E861, 0x577774, 0x571FA0


class Original(live.Original):
    def __init__(self, binary, regions=bytes(0x4000 + 0x3000 * MAPS)):
        super().__init__(binary, regions)
        self.cpu.mem_map(EXTRA, 0x200000)
        self.crossed = 0
        hook = lambda address, call: self.cpu.hook_add(UC_HOOK_CODE, call, begin=address, end=address)
        hook(PICTURES, lambda cpu, *_: cpu.reg_write(self.ip, PICTURES_END))
        hook(REDRAW_MAP, self._value(0))
        hook(CROSS, self.at_crossing)
        self.cpu.ctl_flush_tb()

    def at_crossing(self, *_):
        self.crossed += 1

    def tall(self, y, m):
        return y + APART * m if y >= 0 else y

    def load(self, overlays):
        super().load(overlays)
        self.crossed = 0
        here = self.r(CURRENT, "<i")
        for m in range(MAPS):
            for k, (table, active) in enumerate(zip(REGION_TABLES, live.REGIONS)):
                at = REGION_AT + 0x1000 * (3 * m + k)
                self.w(table + 4 * m, at, "<I")
                if m == here:
                    self.w(active, at, "<I")
            for table, active, size in ((0x607784, 0x60765E, 1), (0x607788, 0x60765F, 1), (0x60778C, 0x607660, 2),
                                        (0x607794, 0x607662, 2)):
                self.cpu.mem_write(table + size * m, bytes(self.cpu.mem_read(active, size)))
        self.cpu.mem_write(REGION_AT, self.regions[0x4000:])

    def build_regions(self, overlays):
        first = super().build_regions(overlays)             # its first half is the place of a game with one map
        return first + bytes(self.cpu.mem_read(REGION_AT, 0x3000 * MAPS))

    def record(self):
        base = sea.UNITS + 40 * self.slot
        text = super().record()
        if text.startswith("gone"):
            return text
        fields, state = text.split(" ", 1)
        fields, m = fields.split(","), self.r(base + 4, "<h")
        fields[1] = str(self.tall(int(fields[1]), m))
        fields[11] = str(self.tall(int(fields[11]), m))
        return f"{','.join(fields)} {state}"

    def rest(self, civ):
        units, plans, notes, marks, _, words = super().rest(civ).split(" ")
        rows = []
        for slot, row in enumerate(units.split(";")):
            if row != "-":
                row = row.split(",")
                row[1] = str(self.tall(int(row[1]), self.r(sea.UNITS + 40 * slot + 4, "<h")))
                row = ",".join(row)
            rows.append(row)
        size = 6 * self.r(sea.MAP_AREA, "<h")
        tiles = b"".join(bytes(self.cpu.mem_read(self.r(TILE_TABLE + 4 * m, "<I"), size)) for m in range(MAPS))
        seen = "".join(str(byte >> civ & 1) for byte in tiles[4::6])
        return " ".join([";".join(rows), self.noted(plans), self.noted(notes), marks, seen, words])

    def noted(self, text):
        out = b""
        for x, y, m, kind, value in struct.iter_unpack("<hhhbb", bytes.fromhex(text)):
            out += struct.pack("<hhhbb", x, self.tall(y, m) if 0 <= m < MAPS else y, 0 if 0 <= m < MAPS else m, kind, value)
        return out.hex()


def fnv(text):
    value = 0xCBF29CE484222325
    for byte in text.encode():
        value = (value ^ byte) * 0x100000001B3 & 0xFFFFFFFFFFFFFFFF
    return f"{value:016x}"


def regions_of(job):
    binary, path = job
    return Original(binary).build_regions(next(live.contexts(path, lambda n: n == 0))[1])


def native(job):
    """`live.native` with this probe."""
    live.Original = Original
    return live.native(job)


def exported(image, **more):
    """The engine's visits by the file that holds their worlds, played unless they are there."""
    if not Path(f"{image}.{SEEDS[0]}").exists():
        subprocess.run(["cargo", "test", "--release", "-p", "engine", "--lib", "export_visits_maps", "--",
                        "--ignored"], cwd=land.ROOT, check=True, stdout=subprocess.DEVNULL,
                       env={**os.environ, "TOTENGINE_VISIT_EXPORT": str(image), **more})
    return {f"{image}.{s}": Path(f"{image}.{s}.engine").read_text().splitlines() for s in SEEDS}


def compared(binary, ours):
    parts = os.cpu_count() or 1
    with ProcessPoolExecutor(parts) as pool:
        maps = dict(zip(ours, pool.map(regions_of, [(binary, path) for path in ours])))
        jobs = [(binary, path, maps[path], i, parts, None) for path in ours for i in range(parts)]
        return sorted((r for part in pool.map(native, jobs) for r in part), key=lambda r: r[:2])


def show(binary, ours, image, only):
    seed, n = only.split(":")
    path = f"{image}.{seed}"
    _, _, key, before, runs, end, _, differs, cause, _ = native(
        (binary, path, regions_of((binary, path)), 0, 1, int(n)))[0]
    head, begin, trace, *_ = ours[path][int(n)].split("|")
    trace = trace.split("/")
    print(key, head, "\n start ", before, "\n engine", begin)
    for k in range(max(len(runs), len(trace))):
        print(k, "native", runs[k] if k < len(runs) else end[:200], "\n  engine", trace[k] if k < len(trace) else "-")
    print("end:", end.split("|")[0], cause, differs)


def tally(report, rows):
    """How the visits of each map came out, those to another map, and those that begin a transporter (orders 11)."""
    by_map = [Counter() for _ in range(MAPS)]
    across, builds = Counter(), Counter()
    for r in rows:
        records = [line.split(",") for line in (r[3], *r[4]) if not line.startswith("gone")]
        places = [int(fields[1]) // APART for fields in records if len(fields) > 9]
        verdict = "equal" if r[7] is None else "different"
        by_map[places[0]][verdict] += 1
        if len(set(places)) > 1:
            across[verdict] += 1
        orders = [fields[9] for fields in records if len(fields) > 9]
        if "11" in orders[1:]:
            builds[verdict] += 1
    report["visits_by_map"] = [dict(c) for c in by_map]
    report["visits_that_cross"], report["visits_that_build"] = dict(across), dict(builds)


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--check", action="store_true", help="fail unless the committed report regenerates")
    p.add_argument("--image", help="reuse (or keep) an export: the path its files begin with")
    p.add_argument("--list", metavar="FILE", help="write every difference to FILE")
    p.add_argument("--only", metavar="SEED:N", help="one visit, run by run")
    a = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    assert live.hashlib.sha256(binary).hexdigest() == land.BINARY_SHA256
    with tempfile.TemporaryDirectory(prefix="visit-maps-", dir=land.ROOT / "target") as directory:
        image = a.image or f"{directory}/worlds"
        ours = exported(image)
        if a.only:
            show(binary, ours, image, a.only)
            return
        rows = compared(binary, ours)
        report = live.summary(rows, ours, a.list)
        report["declaration"] = " ".join(__doc__.split())
        tally(report, rows)
        if not a.list:
            theirs = exported(f"{image}.owned", TOTENGINE_OWNED_GROUND="1")
            again = compared(binary, theirs)
            other = live.summary(again, theirs, None)
            report["with_owned_ground"] = {"visits": other["visits"], "first_differences": other["first_differences"]}
            tally(report["with_owned_ground"], again)
    lines = [f"{key} {fnv(ours[path][n])}" for path, n, key, *_, differs, _, _ in rows
             if differs is None and key.startswith(f"{SEEDS[0]}/") and int(key.split("/")[1].split(":")[0]) <= REPLAYED]
    vectors = "# tools/ai_visit_maps_check.py: game/turn:slot:pass:rand, hash of the visit the original made too\n"
    vectors += "\n".join(lines) + "\n"
    report["vectors"] = {"count": len(lines), "sha256": live.hashlib.sha256(vectors.encode()).hexdigest()}
    text = json.dumps(report, indent=2) + "\n"
    print(json.dumps({k: v for k, v in report.items() if k != "declaration"}, indent=1))
    if a.check:
        if EVIDENCE.read_text() != text or VECTORS.read_text() != vectors:
            sys.exit(f"{EVIDENCE.name}: does not regenerate")
    elif not a.list:
        EVIDENCE.write_text(text)
        VECTORS.write_text(vectors)


if __name__ == "__main__":
    main()
