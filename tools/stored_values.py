#!/usr/bin/env python3
"""What the scenario files say their cities bring in, beside what the engine works out.

A saved city holds its food, shields and trade, its net science and taxes, and its happy and unhappy citizens. The example
`stored_values` (crates/totui/examples) reads every scenario of an installation as the clients do and works the same values
out. Here is a table of it: of each scenario the share of cities that agree, value by value, the least first.

The original writes these values when it goes through a city, so an author who has changed the map, the units or a tax rate since
leaves old ones behind: a difference alone proves nothing. With --native the unpatched civ2.bak works the same cities out, by
its own routines and with the citizens where they are (tools/city_totals_check.py, which this follows), and the tool says of
each city that differs from it what the file, the original and the engine have. "FAULT" is where the original agrees with the
file and the engine does not: that is a rule ours lacks.

  python3 tools/stored_values.py [HOME] [--part TEXT] [--cities] [--native] [--lines FILE]

HOME is CIVTOT_HOME unless given. --cities lists every city that differs from its file; --lines reads the example's output from
a file. --native needs Unicorn. With more than eleven grounds it is the program with that patch of the installed
TOTPP.dll. Cities on other maps are left out.
Names and numbers only; nothing is written but a scratch folder.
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


EXAMPLE = ["cargo", "run", "--release", "-q", "-p", "totui", "--example", "stored_values", "--"]


def table(scenarios):
    """Path, cities, and how many agree in each value; the least agreement first."""
    rows = []
    for s in scenarios:
        cities = s.get("cities") or []
        if cities:
            same = [sum(c["stored"][k] == c["ours"][k] for c in cities) for k in range(len(s["names"]))]
            rows.append((s["path"], len(cities), same))
    return sorted(rows, key=lambda r: (sum(r[2]) / r[1], r[0]))


def recomputed(job):
    """A scenario's cities by the original's routines: what is to be said of them, and how many agree with ours."""
    folder, scenario = job
    import totpp_library as totpp
    from yields_check import OriginalCity
    said, count = [], Counter()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    try:
        original = OriginalCity(binary)
        _, _, rules, cities = original.load_saved(Path(folder), f"{scenario['number']}/file.scn", True)
        rows = rules["TERRAIN"]["rows"]
        asked = [int(r[1]) for r in rules.get("COSMIC2", {}).get("rows", []) if r[0].strip() == "NumberOfTerrainTypes"]
        grounds = 16 if len(rows) >= 48 else asked[0] if asked and len(rows) >= 3 * asked[0] else 11
        if grounds > 11:
            library = totpp.Library(original, totpp.read(os.environ["CIVTOT_HOME"]), [])
            library.call(totpp.GROUNDS_BEGIN)
            assert library.call(totpp.GROUNDS, totpp.CONFIG) == 1
            original.cpu.ctl_flush_tb()
            library.more_grounds(rows, grounds)
            said.append(f"{grounds} grounds, by the patch of TOTPP.dll")
        ours = {c["slot"]: c for c in scenario["cities"] if c["map"] == 0}
        for slot, record in enumerate(cities):
            if slot not in ours:
                continue
            # A route goes by what the file says of the partner, as a game's first turn does.
            original.cpu.mem_write(0x5FD150, b"".join(cities))
            for routine in (0x4C109F, 0x4C13FE, 0x4C1BDF):
                original.call(routine, slot)
            worked = struct.unpack_from("<I", record, 50)[0]
            original.cpu.mem_write(0x653848, bytes(12))
            original.write(0x6537CC, worked >> 26, "<i")
            for tile in range(21):
                if worked & 1 << tile:
                    original.call(0x4C2B1F, slot, tile, 1)
            for routine in (0x4C506E, 0x4C34B6, 0x4C3919, 0x4C45FF):
                original.call(routine, slot)
            after = bytes(original.cpu.mem_read(0x5FD150 + 92 * slot, 92))
            native = [after[82], after[83], *(struct.unpack_from("<h", after, at)[0] for at in (80, 76, 78)), after[84], after[85]]
            city = ours[slot]
            for name, theirs, stored, own in zip(scenario["names"], native, city["stored"], city["ours"]):
                count["equal" if theirs == own else "apart"] += 1
                if theirs != own:
                    word = "FAULT" if theirs == stored else "apart"
                    said.append(f"{word}: {city['name']} of civ {city['owner']}, {name}: original {theirs}, file {stored}, ours {own}")
    except Exception as why:  # A file the probe's loader cannot read is said and passed over.
        said.append(f"left out: {type(why).__name__} {str(why)[:100]}")
    return scenario["path"], said, count


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("home", nargs="?", default=os.environ.get("CIVTOT_HOME"))
    p.add_argument("--part", default="")
    p.add_argument("--cities", action="store_true")
    p.add_argument("--native", action="store_true")
    p.add_argument("--lines")
    a = p.parse_args()
    if a.native:
        if a.lines or not a.home:
            sys.exit("--native reads the installation itself")
        with tempfile.TemporaryDirectory(prefix="stored-values-") as folder:
            command = [*EXAMPLE, a.home, a.part, folder]
            text = subprocess.run(command, check=True, capture_output=True, text=True).stdout
            jobs = [(folder, s) for s in map(json.loads, text.splitlines()) if s.get("cities")]
            total = Counter()
            with ProcessPoolExecutor(os.cpu_count() or 1) as pool:
                for path, said, count in pool.map(recomputed, jobs):
                    total += count
                    print(f"{path}: {count['equal']} values equal, {count['apart']} apart", flush=True)
                    for line in said:
                        print("  " + line)
            print(f"all: {total['equal']} equal, {total['apart']} apart")
        return
    if a.lines:
        with open(a.lines, encoding="utf-8") as file:
            text = file.read()
    elif a.home:
        command = [*EXAMPLE, a.home, a.part]
        text = subprocess.run(command, check=True, capture_output=True, text=True).stdout
    else:
        sys.exit("which installation? Give HOME or set CIVTOT_HOME")
    scenarios = [s for s in map(json.loads, text.splitlines()) if a.part in s["path"]]
    names = next((s["names"] for s in scenarios if "names" in s), [])
    print("cities " + " ".join(f"{n:>8}" for n in names) + "  scenario")
    for path, count, same in table(scenarios):
        print(f"{count:6} " + " ".join(f"{100 * n // count:7}%" for n in same) + f"  {path}")
    for s in scenarios:
        if "error" in s:
            print(f"not read: {s['path']}: {s['error']}")
        for c in s.get("cities", []) if a.cities else []:
            apart = [f"{n} {c['stored'][k]} ours {c['ours'][k]}" for k, n in enumerate(names) if c["stored"][k] != c["ours"][k]]
            if apart:
                print(f"{s['path']} | {c['slot']} {c['name']} of civ {c['owner']}, map {c['map']}: " + ", ".join(apart))


if __name__ == "__main__":
    main()
