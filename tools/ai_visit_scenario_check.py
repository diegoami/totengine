#!/usr/bin/env python3
"""Hold unit visits of `original-units-1` games of the installed scenarios against the unpatched ToT unit loop.

The Rust test plays the four installed scenarios that the policy accepts, 40 turns each, from the plans their files
hold, with a person who only answers and ends turns. It keeps the world before every visit that the 21st run cut off, and
before one other visit for each game, unit role and span of two turns. The comparison is that of
tools/ai_visit_live_check.py, with each scenario's own Rules.txt, scenario flags and maps.
"""

import argparse
import json
import os
import subprocess
import sys
import tempfile
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import ai_visit_live_check as live

land = live.land
EVIDENCE = land.EVIDENCE / "ai-visit-scenario.json"
GAMES = {1: "The Fall of Rome", 2: "Hannibal", 3: "Roman Civil Wars", 4: "Constantine"}


_at_talk = live.Original.at_talk


def at_talk(self, cpu, *rest):
    """Barbarians that stand beside a unit are met as well, and the talk with them is none (`0x526aca`)."""
    sp = cpu.reg_read(self.sp)
    if 0 in (self.r(sp + 4, "<i"), self.r(sp + 8, "<i")):
        self._value(0)(cpu, 0, 0, None)
    else:
        _at_talk(self, cpu, *rest)


live.Original.at_talk = at_talk                        # before the workers are forked


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--check", action="store_true", help="fail unless the committed report regenerates")
    p.add_argument("--image", help="reuse (or keep) an export: the path its files begin with")
    p.add_argument("--list", metavar="FILE", help="write every difference to FILE")
    a = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    assert live.hashlib.sha256(binary).hexdigest() == land.BINARY_SHA256
    with tempfile.TemporaryDirectory(prefix="visit-scenario-", dir=land.ROOT / "target") as directory:
        image = a.image or f"{directory}/worlds"
        if not Path(f"{image}.1").exists():
            subprocess.run(["cargo", "test", "--release", "-p", "engine", "--lib", "export_visits_scenarios", "--",
                            "--ignored"], cwd=land.ROOT, check=True, stdout=subprocess.DEVNULL,
                           env={**os.environ, "TOTENGINE_VISIT_EXPORT": str(image)})
        ours = {f"{image}.{n}": Path(f"{image}.{n}.engine").read_text().splitlines() for n in GAMES}
        parts = os.cpu_count() or 1
        with ProcessPoolExecutor(parts) as pool:
            maps = dict(zip(ours, pool.map(live.regions_of, [(binary, path) for path in ours])))
            jobs = [(binary, path, maps[path], i, parts, None) for path in ours for i in range(parts)]
            rows = sorted((r for part in pool.map(live.native, jobs) for r in part), key=lambda r: r[:2])
    report = live.summary(rows, ours, a.list)
    report["declaration"] = " ".join(__doc__.split())
    report["visits_by_scenario"] = {
        name: {"equal": sum(r[7] is None for r in rows if r[0].endswith(f".{n}")),
               "of": sum(r[0].endswith(f".{n}") for r in rows)} for n, name in GAMES.items()}
    text = json.dumps(report, indent=2) + "\n"
    print(json.dumps({k: v for k, v in report.items() if k != "declaration"}, indent=1))
    if a.check:
        if EVIDENCE.read_text() != text:
            sys.exit(f"{EVIDENCE.name}: does not regenerate")
    elif not a.list:
        EVIDENCE.write_text(text)


if __name__ == "__main__":
    main()
