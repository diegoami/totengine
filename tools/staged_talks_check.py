#!/usr/bin/env python3
"""The talks of the civs 1, 3, 6 and 7 with a person under the scenario option 0x8000 (`0x5f5e50`), from the unpatched
civ2.bak under Unicorn: the whole talk 0x450421 as `person_talks_check.py` runs it, with its contexts, held to the
pairs the option names: civ 6 with anybody, civ 3 with 1 and 6, civ 1 with 3. In one of ten the option is off, in
another the game is no scenario. `without` counts the contexts that end otherwise with the option taken away.

The talks of allies are left out there. `weigh` asks the routine that weighs the person, 0x44729b, for itself, of the same pairs,
half of them allies: whether the civ means war, its price, its fear, its mood and its firmness.

  CIVTOT_HOME=... python3 tools/staged_talks_check.py --report docs/evidence/staged-talks.json \\
      --vectors docs/evidence/staged-talks-vectors.txt
"""
import argparse
import hashlib
import json
import multiprocessing
import os
from collections import Counter
from pathlib import Path

import person_talks_check as person

COUNT, STEP = 1000, 125
WEIGHED, WEIGH = 304, 0x44729B
ALLIES = 9
OPTION, SCENARIO = 0x8000, 0x80
plain = person.context


def named(who, civ):
    return civ == 6 or (civ, who) in ((3, 1), (3, 6), (1, 3))


def staged(on, allies=False):
    def context(rng, kind):
        while True:
            c, who, civ = plain(rng, kind)
            if named(who, civ):
                break
        way = rng.randrange(10)
        c["options"] = c["options"] & ~SCENARIO if way == 0 else c["options"] | SCENARIO
        c["scenario"] = c["scenario"] & ~OPTION if way == 1 or not on else c["scenario"] | OPTION
        if allies and rng.random() < 0.5:
            c["treaties"][civ][who] = c["treaties"][who][civ] = ALLIES
        return c, who, civ
    return context


def weigh(o, index):
    person.context, person.WINDOW = staged(True, True), WEIGH
    line, out = person.run(o, "window", 5000 + index)
    person.WINDOW = person_window
    found = [o.read(at, "<i") for at in (0x5F4654, 0x5F4674, 0x5F4648, 0x5F4670, 0x5F46A4)]
    return "weigh" + line.removeprefix("window") + " weighed=" + ",".join(map(str, found)), out


person_window = person.WINDOW


def work(first):
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = person.Original(binary, person.parse_rules_text(person.RULES.read_text()), first == 0)
    lines, without = [], 0
    for index in range(first, min(first + STEP, COUNT)):
        ends = []
        for on in (True, False):
            person.context = staged(on)
            try:
                ends.append(person.run(o, "window", index))
            except Exception as error:                      # an emulator's error does not pass between processes
                raise RuntimeError(f"{index}, option {on}, at {o.cpu.reg_read(o.ip):#x}: {error}") from None
        lines.append(ends[0])
        without += ends[0][1] != ends[1][1]
    lines += [weigh(o, i) for i in range(first * WEIGHED // COUNT, (first + STEP) * WEIGHED // COUNT)]
    return lines, without, {a for a in o.reached if 0x448977 <= a < 0x448A42 or 0x450972 <= a < 0x450A22 or 0x450FA3 <= a < 0x450FF2}


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    args = parser.parse_args()
    with multiprocessing.Pool() as pool:
        parts = pool.map(work, range(0, COUNT, STEP), chunksize=1)
    lines = [line for part, _, _ in parts for line in part]
    pairs, said = Counter(), Counter()
    for line, out in lines:
        who, civ = (field.split("=")[1] for field in line.split(" ")[1:3])
        if line.startswith("weigh"):
            continue
        pairs[f"civ {civ} to person {who}"] += 1
        said.update(s.split(":")[0] for s in out["said"].split("+"))
    body = ("# The format of person-talks-vectors.txt (tools/staged_talks_check.py).\n" + "\n".join(line for line, _ in lines) + "\n")
    report = {
        "binary": "civ2.bak, Test of Time 1.1, unpatched",
        "binary_sha256": hashlib.sha256((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()).hexdigest(),
        "evidence": "native probe",
        "command": "python3 tools/staged_talks_check.py --report docs/evidence/staged-talks.json --vectors docs/evidence/staged-talks-vectors.txt",
        "cases": COUNT, "weighed": WEIGHED, "pairs": dict(sorted(pairs.items())), "boxes": dict(sorted(said.items())),
        "without the option they end otherwise": sum(n for _, n, _ in parts),
        "instruction starts reached of the option's three places, in the first part": len(set().union(*(r for _, _, r in parts))),
        "vectors_sha256": hashlib.sha256(body.encode()).hexdigest(), "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(body)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in list(report)[4:9]}, indent=1))


if __name__ == "__main__":
    main()
