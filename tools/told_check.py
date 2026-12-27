#!/usr/bin/env python3
"""Which boxes of Game.txt the original opens for what others do to a person, and who is told.

Two parts, both from the unpatched civ2.bak. *Static*: every place that pushes the box's key, with the routine it stands in;
the network's receiver 0x4f0c32 is left out, and a key that stands there alone is told in games over a network only. *Native*:
the 2,000 to 2,300 executed missions each of incite, sabotage, poison, steal-tech and plant-nuclear (their own probes, in
docs/evidence/) with a computer's envoy in a person's city and no network: how often each mission ran, and each box opened.

Keys and addresses only; no text of the installation.   CIVTOT_HOME=... python3 tools/told_check.py [--check]
"""
import argparse
import bisect
import hashlib
import json
import os
import re
import struct
import sys
from collections import Counter
from pathlib import Path

EVIDENCE = Path(__file__).resolve().parent.parent / "docs/evidence"
REPORT = EVIDENCE / "told.json"
RECEIVER = 0x4F0C32
KEYS = """CIVILWAR ENEMYEMBASSY ENEMYINVESTIGATE STEAL SABOTAGEONE SABOTAGETWO WATERSUPPLY PLANTEDNUKE PLANTEDNUKE2 FOILEDAGAIN DESERTED
BLEWITUP SNEAK BREAKCEASE MISSILEATTACK PEARLHARBOR SDI BATTERY BATTERY2 SCRAMBLE MULTIPLEWIN MULTIPLELOSE CITYCAPTURE LOSTWONDER
CAPTUREWONDER TOOKCIV PARTISANS UPYOURS STARTWONDER SWITCHWONDER ABANDONWONDER ALMOSTWONDER BUILT2 MOVECAPITAL MANHATTAN CITYCAPTURE2
CITYWINALLY CITYLOSEALLY SIGNPEACE SIGNALLIED SIGNNATO DECLAREWAR CANCELPEACE CANCELALLIED WARENDS ALLYATTACKING ALLYUNDERATTACK
DESTROYED SCHISM LAUNCHED BARBARIANS BARBARIANSLAND WESAW WESHOT""".split()
# Mission numbers of 0x4a53ab.
MISSIONS = {"0": "embassy", "1": "investigate", "2": "steal", "3": "sabotage", "4": "poison", "5": "plant a device", "6": "incite"}
# Each probe with the mission it is about; it answers for the others what they ask of the world.
VECTORS = {"incite": "6", "sabotage": "3", "poison": "4", "steal-tech": "2", "plant-nuclear": "5"}


def places(data):
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    count, optional = struct.unpack_from("<H", data, pe + 6)[0], struct.unpack_from("<H", data, pe + 20)[0]
    sections = [struct.unpack_from("<8sIIII", data, pe + 24 + optional + 40 * i) for i in range(count)]
    _, _, va, size, raw = next(s for s in sections if s[0].startswith(b".text"))
    text, base = data[raw:raw + size], 0x400000 + va
    starts = [base + m.start() for m in re.finditer(rb"\x55\x8b\xec", text)]
    out = {}
    for key in KEYS:
        found = []
        for m in re.finditer(b"\0" + key.encode() + b"\0", data):
            at = m.start() + 1
            section = next((s for s in sections if s[4] <= at < s[4] + s[3]), None)
            if section:
                push = b"\x68" + struct.pack("<I", 0x400000 + section[2] + at - section[4])
                found += [base + p.start() for p in re.finditer(re.escape(push), text)]
        routines = [(p, starts[bisect.bisect(starts, p) - 1]) for p in sorted(found)]
        out[key] = {"opened at": [f"{p:#x} in {r:#x}" for p, r in routines if r != RECEIVER],
                    "over a network too": any(r == RECEIVER for _, r in routines)}
    return out


def missions():
    ran, boxes = Counter(), Counter()
    for name, own in VECTORS.items():
        for line in (EVIDENCE / f"{name}-vectors.txt").read_text().splitlines():
            if line.startswith("#"):
                continue
            before, after = line.split("->", 1)
            f = before.split()
            thief, victim, people, net = int(f[0]), int(f[1]), int(f[2]), int(f[12])
            if net >= 3 or people >> thief & 1 or not people >> victim & 1:
                continue
            # One that cannot be done falls back to the next; the last one named is done.
            last = after.split()[1].split("+")[-1]
            if last not in (own, "0", "1"):
                continue
            last = MISSIONS[last]
            ran[last] += 1
            boxes.update(f"{last}: {box}" for box in re.findall(r"(?:box|ask):([A-Z0-9_]+)", after))
    return {"missions": dict(sorted(ran.items())), "boxes": dict(sorted(boxes.items()))}


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--check", action="store_true", help="fail unless the committed report regenerates")
    a = p.parse_args()
    data = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    report = {"source": "static reading, and native probes made before", "binary_sha256": hashlib.sha256(data).hexdigest(),
              "declaration": " ".join(__doc__.split()), "boxes": places(data), "a computer's envoy in a person's city": missions()}
    text = json.dumps(report, indent=1) + "\n"
    if not a.check:
        REPORT.write_text(text)
    elif REPORT.read_text() != text:
        sys.exit(f"{REPORT.name}: does not regenerate")
    print(json.dumps(report["a computer's envoy in a person's city"], indent=1))


if __name__ == "__main__":
    main()
