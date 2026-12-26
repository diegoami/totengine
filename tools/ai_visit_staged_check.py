#!/usr/bin/env python3
"""Have the original's computer unit loop make 2,800 staged visits, for the Rust replay `native_staged_visits`.

The Rust test stages authored situations on small generated worlds under the fixture's rules: ships under way, attacks on
stacks and on a city's last defenders with friends and paratroopers near by, Diplomats and strong attackers short of a
rival, transports that arrive or are refused, ground units of every role before an empty city, land units alone at sea,
own stacks in the way, units as they stand, and envoys beside units and ships in the open, which the original bribes or not by itself (0x4a88c9), and weak attackers beside a unit dug in, which its unit AI may buy (0x4a7eb3). The unpatched 0x51b414 makes each visit, as in
tools/ai_visit_live_check.py. A second part runs the original's founding 0x432810 on tiles with every improvement byte but a map transporter's.

Byte +0x0b, who has noticed a unit, is derived by the driver and kept by the original. Each visit is made twice, with
the derived byte and with the kept one; the line holds the first and says when the second was another.

A line holds the key, the unit's record after each dispatcher run, how the visit ended (`cut` at the 21st run, or the
call at which the comparison stops) and a hash (FNV-1a, 64 bits) of what it left elsewhere.
"""

import argparse
import hashlib
import json
import os
import struct
import subprocess
import tempfile
from collections import Counter
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import ai_land_whole_check as land
import ai_visit_live_check as live
import sea_transport_check as sea

VECTORS, REPORT = (land.EVIDENCE / f"ai-visit-staged{end}" for end in ("-vectors.txt", ".json"))
SEEDS = range(1, 5)
# What a tile may hold when a city is founded on it, but for a map transporter (bits 0x82), which `0x572e57` removes.
TILE_BYTES = [byte for byte in range(256) if byte & 0x82 != 0x82]
HEADER = "# tools/ai_visit_staged_check.py, ToT 1.1 civ2.bak, one visit of 0x51b414 a line.\n" \
    "# seed/number-kind:unit:pass:rand [stale|noticed] run / run / ... | end | hash of the rest\n" \
    f"# run: {','.join(live.FIELDS)} ai-generator crt-rand, or gone\n" \
    "# stale: a run read a stack word nothing had written (0x50ee31, -0x11c or -0x16c); not replayed\n" \
    "# noticed: the visit differs where the original keeps byte +0x0b itself instead of taking the driver's\n"


def fnv64(text):
    value = 0xCBF29CE484222325
    for byte in text.encode():
        value = (value ^ byte) * 0x100000001B3 & 0xFFFFFFFFFFFFFFFF
    return f"{value:016x}"


def visits(job):
    binary, path = job
    original = live.Original(binary, live.regions_of((binary, path)))
    engine = Path(f"{path}.engine").read_text().splitlines()
    out = []
    for n, world, key, civ, slot in live.contexts(path, lambda n: True):
        meetings = engine[n].rsplit("|", 1)[1]
        # The staged key has five parts; the loop's pass and the C runtime's state are the last two.
        name, unit, passed, seed = key.split(":")
        made = lambda held: (*original.visit(world, f"{name}:{unit}:{passed}:{seed}", civ, slot, meetings, held)[1:], original.stale)
        (runs, end, stale), kept = made(True), made(False)
        assert not (end + kept[1]).startswith(("error", "stopped")), (key, end, kept[1])
        mark = "stale " if stale or kept[2] else "noticed " if (runs, end) != kept[:2] else ""
        end, _, rest = end.partition("|")
        out.append(f"{key} {mark}{' / '.join(runs) or '-'} | {end or '-'} | {fnv64(rest) if rest else '-'}")
    return out


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--check", action="store_true", help="compare with the stored files")
    p.add_argument("--image", help="reuse (or keep) an export: the path its files begin with")
    a = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    assert hashlib.sha256(binary).hexdigest() == land.BINARY_SHA256
    scratch = land.ROOT / "target"
    scratch.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="visit-staged-", dir=scratch) as directory:
        image = a.image or f"{directory}/worlds"
        if not Path(f"{image}.1").exists():
            subprocess.run(["cargo", "test", "-p", "engine", "--lib", "export_staged_visits", "--", "--ignored"],
                           cwd=land.ROOT, check=True, stdout=subprocess.DEVNULL,
                           env={**os.environ, "TOTENGINE_STAGED_EXPORT": str(image)})
        with ProcessPoolExecutor(os.cpu_count() or 1) as pool:
            lines = [line for part in pool.map(visits, [(binary, f"{image}.{s}") for s in SEEDS]) for line in part]
            worlds = [next(live.contexts(f"{image}.{s}", lambda n: n == 0))[1] for s in SEEDS]
            tiles = list(pool.map(founded, [(binary, world) for world in worlds]))
    text = HEADER + "\n".join(lines) + "\n"
    ends = Counter(line.split(" | ")[1] for line in lines)
    kinds = Counter(line.split("-", 1)[1].split(":")[0] for line in lines)
    report = json.dumps({
        "source": "native probe", "edition": "Test of Time 1.1 (civ2.bak, unpatched)",
        "binary_sha256": land.BINARY_SHA256, "declaration": " ".join(__doc__.split()), "visits": len(lines),
        "runs": sum(line.count(" / ") + 1 for line in lines), "by_kind": dict(sorted(kinds.items(), key=lambda k: int(k[0]))),
        "ends": dict(sorted(ends.items())), "read_stack_garbage": sum(" stale " in line for line in lines),
        "changed_by_the_kept_noticed_byte": sum(" noticed " in line for line in lines),
        "founding": {"routine": "0x432810", "contexts": len(TILE_BYTES) * len(worlds),
                     "tile_byte_after": "(before & 0xbf) | 2" if all(tiles) else "differs"},
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}, indent=2) + "\n"
    assert all(tiles)
    for path, content in ((VECTORS, text), (REPORT, report)):
        if a.check:
            if path.read_text() != content:
                p.exit(1, f"{path.name}: does not regenerate\n")
        else:
            path.write_text(content)
    print(f"{len(lines)} visits, {sum(tiles)} worlds of foundings; " + ("they match" if a.check else "written"))


def founded(job):
    """Whether the original's founding sets the city bit and clears the fortress bit, whatever else the tile holds."""
    binary, world = job
    original = live.Original(binary)
    original.load(world)
    width, area = original.r(sea.MAP_W, "<h"), original.r(sea.MAP_AREA, "<h")
    tiles = bytes(original.cpu.mem_read(sea.TILE_BASE, 6 * area))
    tile = next(i for i in range(area) if tiles[6 * i] & 15 != sea.OCEAN and not tiles[6 * i + 1] & 3
                and 3 < i // (width // 2) < area // (width // 2) - 3)
    y = tile // (width // 2)
    x = 2 * (tile % (width // 2)) + (y & 1)
    good = True
    for byte in TILE_BYTES:
        original.load(world)
        original.w(sea.TILE_BASE + 6 * tile + 1, byte, "<B")
        original.cpu.mem_write(0x10F000, struct.pack("<Iiiii", sea.SENTINEL, x, y, 1, 0))
        original.cpu.reg_write(original.sp, 0x10F000)
        original.end = None
        original.cpu.emu_start(0x432810, 0x432A78, timeout=60_000_000)
        good &= original.r(sea.TILE_BASE + 6 * tile + 1, "<B") == byte & 0xBF | 2
    return good


if __name__ == "__main__":
    main()
