#!/usr/bin/env python3
"""Ask the unpatched ToT production wrapper what a city builds next, on positions of watched scenario games.

The Rust test plays installed scenarios with `original-units-1` in every seat and keeps the world before every so-manyth
question of a city. The original's wrapper `0x434d81(city, 99)` and its chooser `0x47e26b` run on the same position.
Compared are the item
and the state it leaves the AI's random numbers in. What the last city recalculation published
(`0x6537d0`..`0x65389c`) is the engine's own."""

import argparse
import json
import multiprocessing
import os
import struct
import subprocess
import tempfile
from collections import Counter
from pathlib import Path

import ai_visit_live_check as live
import original_production_check as production

EVIDENCE = live.land.EVIDENCE / "production-live.json"
GAMES = (("Hannibal", "Scenario/Hannibal/Hannibal.scn", 7, 200, 29),
         ("The Fall of Rome", "FallRome/ROMFALL.scn", 7, 112, 47),
         ("AE 1200 BC", "Scenario/ToT_AE-1200BC/ae-1200b.scn", 7, 150, 47))


class Machine(production.Machine):
    """`production.Machine` on a position of a game: the map stands where the overlays put it."""

    def __init__(self):
        super().__init__()
        if not self._mapped(0x200000):
            self.uc.mem_map(0x200000, 0x200000)
        for address, popped in production.WINDOW.items():          # the wrapper's message window
            self.uc.hook_add(production.unicorn.UC_HOOK_CODE, self._quiet, popped, address, address)
        self.uc.ctl_flush_tb()

    @staticmethod
    def _quiet(uc, _address, _size, popped):
        esp, eip = production.ux.UC_X86_REG_ESP, production.ux.UC_X86_REG_EIP
        sp = uc.reg_read(esp)
        uc.reg_write(eip, struct.unpack("<I", uc.mem_read(sp, 4))[0])
        uc.reg_write(esp, sp + 4 + popped)

    def _mapped(self, address):
        return any(a <= address <= b for a, b, _p in self.uc.mem_regions())

    def image(self, overlays, waters=()):
        image = bytearray(self.pristine)
        for address, data in overlays:
            at = address - production.DATA
            if 0 <= at < len(image):
                image[at:at + len(data)] = data
            else:
                self.uc.mem_write(address, data)
        for i, touched in enumerate(waters):
            at = live.LANDMASSES + 40 * i + 7 - production.DATA
            image[at:at + 32] = touched
        return bytes(image)

    def ask(self, overlays, waters, city):
        out = self.whole((self.image(overlays, waters), bytes(production.pairing.SCRATCH_SIZE)), (city, 99), routine=production.WRAPPER)
        after = out["after"][0]
        item = after[0x5fd150 + 92 * city + 0x3b - production.DATA]
        state, = struct.unpack_from("<I", after, production.OWN_STATE - production.DATA)
        return item - 256 * (item > 127), state, out


def live_gold(overlays, civ):
    """What the civ has in its treasury on this position."""
    at = 0x5F68AA + 3348 * civ
    return next(struct.unpack_from("<i", data, at - a)[0] for a, data in reversed(overlays) if a <= at < a + len(data) - 3)


def native(job):
    path, waters, part, parts = job
    machine, rows = Machine(), []
    engine = Path(f"{path}.engine").read_text().splitlines()
    for n, world, key, civ, city in live.contexts(path, lambda n: n % parts == part):
        ours, *_, left = engine[n].split("|")
        try:
            item, state, out = machine.ask(world, waters, city)
        except RuntimeError as error:
            rows.append((n, key, civ, city, (int(ours), left), None, str(error), None, engine[n], False))
            continue
        rich = live_gold(world, civ) >= 10_000
        rows.append((n, key, civ, city, (int(ours), left), (item, f"{state:08x}"), out["best"], out["scores"], engine[n], rich))
    return rows


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--check", action="store_true", help="fail unless the committed report regenerates")
    p.add_argument("--image", help="reuse (or keep) an export: the path its files begin with")
    p.add_argument("--list", metavar="FILE", help="write every difference to FILE")
    p.add_argument("--games", help="other games: NAME|FILE|SEED|TURNS|EVERY, divided by ;")
    a = p.parse_args()
    games = GAMES if not a.games else [tuple(g.split("|")) for g in a.games.split(";")]
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    assert live.hashlib.sha256(binary).hexdigest() == live.land.BINARY_SHA256
    report, listing = {}, []
    with tempfile.TemporaryDirectory(prefix="production-live-", dir=live.land.ROOT / "target") as directory:
        image = a.image or f"{directory}/worlds"
        if not Path(f"{image}.1").exists():
            subprocess.run(["cargo", "test", "--release", "-p", "engine", "--lib", "export_production_live", "--", "--ignored"],
                           cwd=live.land.ROOT, check=True, stdout=subprocess.DEVNULL,
                           env={**os.environ, "TOTENGINE_PRODUCTION_EXPORT": image,
                                "TOTENGINE_PRODUCTION": ";".join("|".join(map(str, g[1:])) for g in games)})
        parts = os.cpu_count()
        with multiprocessing.Pool(parts) as pool:
            for number, game in enumerate(games, 1):
                # Which waters each land touches, as the original finds it; no land turns into sea in these games.
                regions, = pool.map(live.regions_of, [(binary, f"{image}.{number}")])
                waters = [regions[0x2000 + 32 * i:0x2000 + 32 * i + 32] for i in range(256)]
                jobs = [(f"{image}.{number}", waters, part, parts) for part in range(parts)]
                rows = sorted((r for some in pool.map(native, jobs) for r in some), key=lambda r: r[0])
                same = Counter("equal" if r[4] == r[5] else "error" if r[5] is None else "different" for r in rows)
                report[game[0]] = {"asked": len(rows), **dict(sorted(same.items())),
                                   "asked of a civ with 10,000 gold or more": sum(r[9] for r in rows)}
                listing += [(game[0], r) for r in rows if r[4] != r[5]]
    if a.list:
        Path(a.list).write_text("".join(f"{g} {r}\n" for g, r in listing))
    text = json.dumps({"source": "tools/production_live_check.py", "binary_sha256": live.land.BINARY_SHA256,
                       "declaration": " ".join(__doc__.split()), "games": report}, indent=1) + "\n"
    print(json.dumps(report))
    if a.games:
        return
    if a.check:
        assert EVIDENCE.read_text() == text, "the report differs"
    else:
        EVIDENCE.write_text(text)


if __name__ == "__main__":
    main()
