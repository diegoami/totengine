#!/usr/bin/env python3
"""Original Spy's technology list 0x53b26b(thief, victim) (#566) inside the Steal Technology
mission 0x4a5f29, executed from the unpatched civ2.bak under Unicorn.

`tools/steal_tech_check.py` stops the run where the human Spy's STEALSPECIFIC answer opens the
list; this probe lets it run: the pre-check 0x4a4bda, the list, the grant 0x49dedf (recorded),
the escape 0x4a46c6 with mode 1 and the city flag. The list offers, in order of advance, each
one the victim knows and the thief does not that exists, is not one of the scenario's five
(0x1f, 0x36, 0xf, 0x47, 0x15 when 0x607640 & 0x80 and 0x5f5e50 & 0x10) and whose group
(0x4a2111) is allowed for both civs; the human picks one (the case's index into the offered
list), the original grants it. A list with no row ends without a grant.

Run unchanged: the knowledge test 0x49c820 and the group test 0x4a2111 and everything the steal
probe runs. Replaced callees: the menu object (0x557b4b/0x559254/0x409580/0x42f8d0: the offered
rows are recorded and the pick is the case's), the advance value 0x49c95d (0, only its sign
against -999 decides whether a row counts), the notices 0x4a2510/0x4357ec/0x49fd08 and the
steal probe's stubs. The vectors hold synthetic numbers only.
"""

import argparse
import hashlib
import json
import os
import random
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import steal_tech_check as sc  # noqa: E402

LIST = 0x53B26B
SETTINGS, SCENARIO = 0x607640, 0x5F5E50
# The steal probe stops at 0x53b26b: move that stop to an address the run never reaches.
sc.ESCAPE_STOP = 0x10F100


class Original(sc.Original):
    FIRST_STOP = 3
    THISCALL = {**sc.THISCALL, 0x42F8D0: 4}

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.cpu.hook_add(UC_HOOK_CODE, self._enter, begin=LIST, end=LIST)
        for address in (0x4A2510, 0x4357EC, 0x49FD08, 0x49C95D):
            self.cpu.hook_add(UC_HOOK_CODE, self._stub(address, 0), begin=address, end=address)

    def _enter(self, cpu, _address, _size, _):
        self.listed = True

    def call(self, routine, *args):
        self.listed, self.offered = False, []
        super().call(routine, *args)

    def _stub(self, address, pop):
        base = super()._stub(address, pop)
        if address == 0x559254:
            def item(cpu, a, size, user):
                before = len(self.items)
                base(cpu, a, size, user)
                if self.listed and len(self.items) > before:
                    self.offered.append(self.items.pop())
            return item
        if address == 0x409580:
            def pick(cpu, a, size, user):
                base(cpu, a, size, user)
                if self.listed:
                    index = self.case["tech_pick"]
                    cpu.reg_write(self.ax, self.offered[index % len(self.offered)]
                                  if self.offered else 0xFFFFFFFF)
            return pick
        return base


def random_case(rng, worlds):
    case = sc.random_case(rng, worlds)
    if rng.random() < 0.8:
        civ = case["civ"]
        case["human"] |= 1 << civ
        case["active"] = civ
        case["type"] = sc.SPY
        case["pick"] = 2
        case["specific"] = 1
        case["hard"] = 1
        case["ask"] = 1
    case["tech_pick"] = rng.randrange(1000)
    case["settings"] = rng.choice((0, 0x80))
    case["scenario"] = rng.choice((0, 0x10, 0x11))
    return case


def run_case(o, case, worlds):
    o.reset_extra = None
    sc.setup(o, case, worlds)
    o.w(SETTINGS, case["settings"], "<H")
    o.w(SCENARIO, case["scenario"], "<H")
    o.case = case
    o.call(sc.dc.MISSION, sc.THIEF_SLOT, sc.CITY_SLOT)
    civ, owner = case["civ"], case["owner"]
    base = sc.UNITS + 40 * sc.THIEF_SLOT
    return {
        "items": list(o.items), "dispatched": list(o.dispatched), "stopped": o.stopped,
        "calls": list(o.calls), "draws": o.draws_used,
        "treaty": o.r(sc.TREATY + civ * sc.CIV_STRIDE + 4 * owner, "<I"),
        "back": o.r(sc.TREATY + owner * sc.CIV_STRIDE + 4 * civ, "<I"),
        "spent": o.r(base + 0x0A, "<B"), "x": o.r(base, "<h"), "y": o.r(base + 2, "<h"),
        "word": o.r(base + 6, "<H"),
        "flags": o.r(sc.CITIES + 92 * sc.CITY_SLOT + 6, "<I"),
        "listed": o.listed, "offered": list(o.offered),
    }


def encode(case, result, worlds):
    line = sc.encode(case, result, worlds)
    head, tail = line.split(" -> ")
    extra = f"{case['tech_pick']} {case['settings']:x} {case['scenario']:x}"
    offered = "+".join(str(t) for t in result["offered"]) or "-"
    return f"{head} {extra} -> {tail} {int(result['listed'])} {offered}"


HEADER = (
    "# civ owner human active type veteran spent treaty(hex) back(hex) marco manhattan "
    "difficulty net owner_word owner_gov game_word(hex) apollo mask_byte exempt(3) world "
    "leader thief_techs victim_techs city_flags(hex) size palace defenders(type:veteran) "
    "chain(order of the defenders) own_cities(x:y) flat width draws pick ask hard specific "
    "barb_option tech_pick(index into the list) settings(hex,0x607640) scenario(hex,0x5f5e50) "
    "-> items dispatched stopped draws_used treaty back spent x y unit_word(hex) city_flags(hex) "
    "calls listed(0/1: the list was opened) offered(rows the list offered)"
)


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--home", default=os.environ.get("CIVTOT_HOME"))
    p.add_argument("--count", type=int, default=2000)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    if not a.home:
        p.error("set CIVTOT_HOME or pass --home")
    binary = (Path(a.home) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(5663)
    worlds = [sc.make_world(rng) for _ in range(sc.WORLDS)]
    lines = [HEADER] + [sc.world_line(i, w) for i, w in enumerate(worlds)]
    summary = {"cases": a.count, "listed": 0, "empty": 0, "granted": 0}
    for _ in range(a.count):
        case = random_case(rng, worlds)
        result = run_case(o, case, worlds)
        if result["listed"]:
            summary["listed"] += 1
            summary["empty"] += not result["offered"]
            summary["granted"] += any(c.startswith("grant:") for c in result["calls"])
        lines.append(encode(case, result, worlds))
    text = "\n".join(lines) + "\n"
    report = {
        "source": "civ2.bak", "source_sha256": hashlib.sha256(binary).hexdigest(),
        "routine": "0x53b26b (the human Spy's technology list) inside 0x4a5f29",
        "summary": summary, "declaration": " ".join(__doc__.split()),
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
    }
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(summary))


if __name__ == "__main__":
    main()
