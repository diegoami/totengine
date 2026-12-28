#!/usr/bin/env python3
"""Who counts among the specialists, and what barbarians know: the original's money and mood in authored cities.

The unpatched civ2.bak works out one city under Unicorn, in the worlds of tools/palace_waste_check.py and by the same
routines, and by 0x4c45ff besides (corruption, trade by rates 0x4c3f0c, mood). No call is replaced. The city is of a computer's
civ or the barbarians', of up to 63 people, many of them specialists, with temples, colosseums and cathedrals and any of the
advances that these go by; nothing comes from the installation but the executable.

What the routines say. 0x4c1048 counts a kind of specialist in the sixteen places of the record, so that those beyond the
sixteenth bring in nothing, though 0x4c1002 shows them as entertainers; the bound on happy and unhappy people takes away all of
them (0x6537cc). 0x49c820 says that civ 0 knows no advance.

  CIVTOT_HOME=... python3 tools/crowded_city_check.py --write | --check
"""
import argparse
import hashlib
import json
import os
import random
import struct
import sys
from pathlib import Path

import palace_waste_check as palace
from totctl import parse_rules_text

EVIDENCE = Path(__file__).resolve().parents[1] / "docs/evidence"
VECTORS, REPORT = EVIDENCE / "crowded-city-vectors.txt", EVIDENCE / "crowded-city.json"
CASES = 800
ADVANCES = (9, 15, 24, 55, 56, 82)
BUILDINGS = (4, 5, 6, 10, 11, 12, 14, 22)


def random_case(rng):
    case = palace.random_case(rng)
    case["units"] = []
    case["humans"] = 0
    city = case["cities"][0]
    city["owner"] = rng.choice((0, 1, 1, 2, 3))
    size = city["size"] = rng.choice((rng.randrange(1, 12), rng.randrange(12, 40), rng.randrange(36, 64)))
    worked = city["worked"] & 0xFFFFF
    while bin(worked).count("1") > size:
        worked &= worked - 1
    idle = min(63, size - bin(worked).count("1"))
    city["worked"] = worked | 1 << 20 | idle << 26
    city["built"] |= sum(1 << b for b in BUILDINGS if rng.random() < 0.4)
    case["specialists"] = sum(rng.choice((1, 1, 1, 2, 3)) << 2 * k for k in range(min(idle, 16)))
    case["advances"] = sum(1 << a for a in ADVANCES if rng.random() < 0.6)
    science = rng.randrange(11)
    case["rates"] = (science, rng.randrange(11 - science))
    return case


def run_case(o, case):
    palace.setup(o, case)
    city = case["cities"][0]
    civ = palace.CIV + 3348 * city["owner"]
    known = bytes(o.cpu.mem_read(civ + 96, 13))
    o.cpu.mem_write(civ + 96, bytes(a | b for a, b in zip(known, case["advances"].to_bytes(13, "little"))))
    for at, rate in ((27, case["rates"][0]), (28, case["rates"][1])):
        o.write(civ + at, rate, "<B")
    o.write(palace.CITY + 24, case["specialists"], "<I")
    for address in (0x4C109F, 0x4C13FE, 0x4C1BDF):
        o.call(address, 0)
    o.cpu.mem_write(0x653848, bytes(12))
    o.write(0x6537CC, city["worked"] >> 26, "<i")
    for k in range(21):
        if city["worked"] >> k & 1:
            o.call(0x4C2B1F, 0, k, 1)
    for address in (0x4C506E, 0x4C34B6, 0x4C3919, 0x4C45FF):
        o.call(address, 0)
    after = bytes(o.cpu.mem_read(palace.CITY, 92))
    trade, science, taxes = (struct.unpack_from("<h", after, at)[0] for at in (80, 76, 78))
    return trade, o.word(0x65387C), science, taxes, after[84], after[85]


def build():
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    text = palace.RULES.read_text()
    o, rng = palace.Original(binary, parse_rules_text(text)), random.Random(1048)
    lines, crowded, barbarian = [], 0, 0
    for _ in range(CASES):
        case = random_case(rng)
        out = run_case(o, case)
        zero = dict.fromkeys(("capital", "distance", "link", "support", "waste", "shields"), 0)
        world = palace.encode(case, zero).split(" -> ")[0]
        lines.append(f"{world} {case['specialists']} {case['advances']:x} {case['rates'][0]} {case['rates'][1]} -> "
                     + " ".join(map(str, out)))
        crowded += case["cities"][0]["worked"] >> 26 > 16
        barbarian += case["cities"][0]["owner"] == 0
    head = ("# tools/crowded_city_check.py; the world as in palace-waste-vectors.txt, then the specialists' record, the civ's "
            "advances (bits, hex), its science and tax rates -> trade luxuries science taxes happy unhappy of city 0\n")
    vectors = head + "\n".join(lines) + "\n"
    report = {"source": "native probe", "command": "python3 tools/crowded_city_check.py --check",
              "binary_sha256": hashlib.sha256(binary).hexdigest(), "cities": CASES, "with_more_than_16_specialists": crowded,
              "of_the_barbarians": barbarian, "scope": " ".join(__doc__.split()),
              "vectors_sha256": hashlib.sha256(vectors.encode()).hexdigest()}
    return vectors, json.dumps(report, indent=2) + "\n"


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--write", action="store_true")
    p.add_argument("--check", action="store_true")
    a = p.parse_args()
    vectors, report = build()
    print({k: v for k, v in json.loads(report).items() if isinstance(v, int)})
    if a.write:
        VECTORS.write_text(vectors)
        REPORT.write_text(report)
    if a.check and (VECTORS.read_text(), REPORT.read_text()) != (vectors, report):
        sys.exit("does not regenerate")


if __name__ == "__main__":
    main()
