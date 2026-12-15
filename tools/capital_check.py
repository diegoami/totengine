#!/usr/bin/env python3
"""Original capture dispatcher 0x53c765(city, captor, mode), its first part (#566): from the
first instruction to 0x53d2ee, executed from the unpatched civ2.bak under Unicorn.

That part does the following, run natively: MAKEAGGRESSION for a mode below 2 (recorded), the
treaty bits `0x10000`/`0x400000`/`0x800`/`0x10` between captor and victim, the civil-war test
(`0x53b99f`/`0x53b6ba`, answered from the case and recorded), the loot `0x53adc6` and, when the
city holds the Palace, the search for the new capital (size, distance `0x566dad`, stack, buildings,
landmass), the purchase question and the 1000-gold payment that moves it.

Replaced callees: the dialogs and notices (recorded), the civil-war routines `0x53b99f`/`0x53b6ba`
(the case's answers), MAKEAGGRESSION `0x53ac50` (recorded), the human-side tests
`0x487ccf`/`0x487cfd`/`0x487d82` (the case's answers), the tile routines `0x5701d1` (landmass),
`0x5691ed`/`0x56b64b` (units of the civ on the tile) answered from the case, the clock `0x41aee0`
and the wonder test `0x444a61` (the case). Run unchanged: `0x4545d2`, `0x454500`, `0x53adc6`,
`0x43002e`, `0x4300af`, `0x566dad`. The vectors hold synthetic numbers only.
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

ROUTINE, STOP = 0x53C765, 0x53D2EE
CITIES, CIVS, CIV_STRIDE, TREATY = sc.CITIES, sc.CIVS, sc.CIV_STRIDE, sc.TREATY
CITY_COUNT, CUR_MAP, MAP_W = sc.CITY_COUNT, sc.CUR_MAP, sc.MAP_W
RANK, ACTIVE_HUMAN, CIV_CITIES, CIV_GOV, REPLY = 0x607772, 0x607771, 0x5F6910, 0x5F68BD, 0x65B4A0
GOLD_AT = 0x5F68AA  # + civ * CIV_STRIDE
EXTRA = [0x53AC50, 0x53B99F, 0x53B6BA, 0x487CCF, 0x487CFD, 0x487D82, 0x434D81, 0x41AEE0,
         0x5701D1, 0x5691ED, 0x56B64B, 0x41B080, 0x5B1220]
THISCALL = {0x468ADE: 8}
SLOTS = 9
BUILDINGS = 0x36


class Original(sc.Original):
    FIRST_STOP = 8

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        for address in EXTRA:
            self.cpu.hook_add(UC_HOOK_CODE, self._extra(address, 0), begin=address, end=address)
        for address, pop in THISCALL.items():
            self.cpu.hook_add(UC_HOOK_CODE, self._extra(address, pop), begin=address, end=address)
        self.cpu.hook_add(UC_HOOK_CODE, self._stop(STOP), begin=STOP, end=STOP)

    def _extra(self, address, pop):
        base = super()._stub(address, pop)

        def hook(cpu, a, size, user):
            esp = cpu.reg_read(self.sp)
            args = struct.unpack("<4i", cpu.mem_read(esp + 4, 16))
            c = self.case
            result = None
            if address == 0x53AC50:
                self.calls.append(f"aggression:{args[0]}:{args[1]}")
            elif address == 0x53B99F:
                result = c["war_check"]
            elif address == 0x53B6BA:
                self.calls.append(f"civil_war:{args[0]}")
                result = c["war_civ"]
            elif address == 0x487CCF:
                result = c["remote"][args[0]]
            elif address == 0x487CFD:
                result = c["flag1"][args[0]]
            elif address == 0x487D82:
                self.calls.append(f"lost:{args[0]}")
            elif address == 0x434D81:
                self.calls.append(f"palace:{args[0]}:{args[1]}")
            elif address == 0x41AEE0:
                self.clock += 0x700
                result = self.clock
            elif address == 0x5701D1:
                result = c["land"][(args[0], args[1])]
            elif address == 0x5691ED:
                result = args[0] * 64 + args[1]
            elif address == 0x56B64B:
                result = c["stack"][(args[0] // 64, args[0] % 64)]
            elif address == 0x41B080:
                self.calls.append(f"number:{args[1]}")
            elif address == 0x468ADE:
                pass
            base(cpu, a, size, user)
            if result is not None:
                cpu.reg_write(self.ax, result & 0xFFFFFFFF)
        return hook

    def _stub(self, address, pop):
        base = super()._stub(address, pop)
        if address in (0x40CEF0, 0x41F4B8, 0x4F0910):
            def note(cpu, a, size, user):
                esp = cpu.reg_read(self.sp)
                args = struct.unpack("<4i", cpu.mem_read(esp + 4, 16))
                if address == 0x40CEF0:
                    self.calls.append(f"text:{args[0]}")
                elif address == 0x41F4B8:
                    self.calls.append(f"word:{args[0]}")
                elif address == 0x4F0910:
                    if self.case["reply"] >= 0:
                        self.w(REPLY, self.case["reply"], "<i")
                base(cpu, a, size, user)
            return note
        if address == 0x40CF90:
            def hook(cpu, a, size, user):
                base(cpu, a, size, user)
                cpu.reg_write(self.ax, self.case["yes"])
            return hook
        if address == 0x444A61:
            def wonder(cpu, a, size, user):
                esp = cpu.reg_read(self.sp)
                args = struct.unpack("<3i", cpu.mem_read(esp, 12))
                base(cpu, a, size, user)
                cpu.reg_write(self.ax, int(args[2] == 6 and self.case["wonder"]))
            return wonder
        return base

    def call(self, routine, *args):
        self.clock = 0
        super().call(routine, *args)


def random_case(rng):
    captor, victim = rng.sample(range(1, 8), 2)
    human = rng.choice((0, 1 << captor, 1 << victim, (1 << captor) | (1 << victim), 0xFF, 1 << captor))
    cities = []
    for k in range(rng.choice((1, 2, 3, 4, 5, 6, 7, 8))):
        cities.append({
            "x": rng.randrange(0, 40, 2) + (k % 2), "y": rng.randrange(0, 30),
            "owner": victim, "size": rng.choice((3, 7, 8, 8, 9, 9, 10, 12, 14, 15, 16)),
            "orig": rng.choice((victim, victim, captor, 0)),
            "buildings": sum(1 << b for b in (8, 11, 17, 27) if rng.random() < 0.3),
            "flags": rng.choice((0, 0, 1)),
            "land": rng.choice((1, 1, 2)), "stack": rng.choice((0, 1, 2, 3, 5, 8)),
        })
        if k and rng.random() < 0.1:
            cities[-1]["owner"] = rng.choice([c for c in range(8) if c != victim])
        elif k and rng.random() < 0.4:
            cities[-1]["owner"], cities[-1]["orig"] = captor, victim
    target = rng.randrange(len(cities))
    cities[target]["buildings"] |= (1 << 1) if rng.random() < 0.7 else 0
    cities[target]["size"] = rng.choice((1, 6, 8, 12, 14, 15, 16, 20))
    return {
        "captor": captor, "victim": victim, "mode": rng.choice((0, 1, 2)), "human": human,
        "active": rng.choice((captor, victim, 0, rng.randrange(8))),
        "net": rng.choice((0, 0, 0, 3, 4)), "difficulty": rng.choice((0, 1, 2, 3, 5)),
        "ranks": [rng.randrange(8) for _ in range(8)], "first_human": rng.randrange(8),
        "counts": [rng.choice((0, 3, 4, 5, 9, 11, 12, 13)) for _ in range(8)],
        "gov": [rng.choice((0, 1, 3, 6, 6)) for _ in range(8)],
        "gold": [rng.choice((0, 300, 999, 1000, 1500, 2000, 5000)) for _ in range(8)],
        "treaty": [[rng.choice((0, 0, 0x2, 0x10, 0x400000, 0x800, 0x10000)) for _ in range(8)]
                   for _ in range(8)],
        "cities": cities, "target": target, "wonder": rng.randrange(2), "war_check": rng.choice((0, 0, 1)),
        "war_civ": rng.choice([-1, -1] + list(range(len(cities)))), "remote": [rng.choice((0, 0, 2)) for _ in range(8)],
        "flag1": [rng.choice((0, 1)) for _ in range(8)],
        "yes": rng.randrange(2), "reply": rng.choice((-1, 0, 1)), "width": rng.choice((40, 50)),
        "flat": rng.random() < 0.3, "land0": rng.choice((1, 1, 2)),
        "unit": 0, "hard": rng.randrange(2), "ask": 0, "specific": 0, "draws": [1], "pick": -1, "marco": 0, "manhattan": -1,
    }


def setup(o, case):
    o.reset()
    o.w(sc.HUMAN_MASK, case["human"], "<B")
    o.w(sc.ACTIVE_CIV, case["active"], "<i")
    o.w(sc.NET_MODE, case["net"], "<B")
    o.w(sc.DIFFICULTY, case["difficulty"], "<B")
    o.w(CUR_MAP, 0, "<i")
    o.w(MAP_W, case["width"], "<h")
    o.w(sc.GAME_FLAGS, 0x8000 if case["flat"] else 0, "<H")
    o.w(ACTIVE_HUMAN, case["first_human"], "<B")
    o.w(sc.BATTLE, 0, "<h")
    for civ in range(8):
        o.w(RANK + civ, case["ranks"][civ], "<B")
        o.w(CIV_CITIES + civ * CIV_STRIDE, case["counts"][civ], "<h")
        o.w(CIV_GOV + civ * CIV_STRIDE, case["gov"][civ], "<B")
        o.w(GOLD_AT + civ * CIV_STRIDE, case["gold"][civ], "<i")
        for other in range(8):
            o.w(TREATY + civ * CIV_STRIDE + 4 * other, case["treaty"][civ][other], "<I")
    o.cpu.mem_write(CITIES, bytes(92 * SLOTS))
    case["land"], case["stack"] = {}, {}
    for slot, c in enumerate(case["cities"]):
        rec = bytearray(92)
        struct.pack_into("<hhh", rec, 0, c["x"], c["y"], 0)
        struct.pack_into("<I", rec, 6, c["flags"])
        rec[0x0A], rec[0x0B], rec[0x0C] = c["owner"], c["size"], c["orig"]
        rec[BUILDINGS:BUILDINGS + 5] = c["buildings"].to_bytes(5, "little")
        struct.pack_into("<I", rec, 0x56, 1000 + slot)
        o.cpu.mem_write(CITIES + 92 * slot, bytes(rec))
        case["land"][(c["x"], c["y"])] = c["land"]
        case["stack"][(c["x"], c["y"])] = c["stack"]
    o.w(CITY_COUNT, len(case["cities"]), "<h")


def run_case(o, case):
    setup(o, case)
    o.case = case
    o.call(ROUTINE, case["target"], case["captor"], case["mode"])
    v, k = case["victim"], case["captor"]
    cities = [(o.r(CITIES + 92 * i + 0x0A, "<B"),
               int.from_bytes(o.cpu.mem_read(CITIES + 92 * i + BUILDINGS, 5), "little"))
              for i in range(len(case["cities"]))]
    return {
        "stopped": o.stopped, "calls": list(o.calls),
        "treaty": [[o.r(TREATY + a * CIV_STRIDE + 4 * b, "<I") for b in (v, k)] for a in (v, k)],
        "gold": [o.r(GOLD_AT + civ * CIV_STRIDE, "<i") for civ in (v, k)],
        "cities": cities,
        "marks": [i for i in range(len(case["cities"]))
                  if o.r(CITIES + 92 * i + 0x3B, "<B") == 0xFF],
    }


def joined(values):
    return "+".join(str(x) for x in values) or "-"


def encode(case, result):
    cs = joined(
        f"{c['x']}:{c['y']}:{c['owner']}:{c['size']}:{c['orig']}:{c['buildings']:x}:{c['flags']}"
        f":{c['land']}:{c['stack']}" for c in case["cities"])
    treaty = ",".join(f"{x:x}" for row in case["treaty"] for x in row)
    out = joined(f"{o}:{b:x}" for o, b in result["cities"])
    tr = joined(f"{x:x}" for row in result["treaty"] for x in row)
    return (
        f"{case['captor']} {case['victim']} {case['mode']} {case['human']} {case['active']} "
        f"{case['net']} {case['difficulty']} {joined(case['ranks'])} {case['first_human']} "
        f"{joined(case['counts'])} {joined(case['gov'])} {joined(case['gold'])} {treaty} {cs} "
        f"{case['target']} {case['wonder']} {case['war_check']} {case['war_civ']} "
        f"{joined(case['remote'])} {joined(case['flag1'])} {case['yes']} {case['reply']} {case['width']} "
        f"{int(case['flat'])} -> {result['stopped'] or '-'} {tr} {joined(result['gold'])} {out} "
        f"{joined(result['calls'] + ['mark:%d' % m for m in result['marks']]).replace(' ', '_')}"
    )


HEADER = (
    "# captor victim mode human active net difficulty ranks first_human counts gov gold "
    "treaty(8x8 hex) cities(x:y:owner:size:orig:buildings(hex):flags:landmass:stack) target wonder "
    "war_check war_civ remote(flag 2) flag1 yes reply width flat -> stopped treaty(victim,captor rows hex) "
    "gold(victim,captor) cities(owner:buildings) calls"
)


def run(binary, count, seed=5663):
    o = Original(binary)
    rng = random.Random(seed)
    lines = [HEADER]
    summary = {"cases": count, "palace": 0, "moved": 0, "asked": 0, "civil_war": 0,
               "aggression": 0, "stopped": 0}
    for _ in range(count):
        case = random_case(rng)
        result = run_case(o, case)
        calls = result["calls"]
        summary["stopped"] += int(result["stopped"] == STOP)
        summary["palace"] += int(case["cities"][case["target"]]["buildings"] & 2 != 0)
        summary["moved"] += int(any(c.startswith("palace:") or c.startswith("hard:") for c in calls))
        summary["civil_war"] += int(any(c.startswith("civil_war") for c in calls))
        summary["aggression"] += int(any(c.startswith("aggression") for c in calls))
        lines.append(encode(case, result))
    return lines, summary


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--home", default=os.environ.get("CIVTOT_HOME"))
    p.add_argument("--count", type=int, default=2000)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    binary = (Path(a.home) / "civ2.bak").read_bytes()
    lines, summary = run(binary, a.count)
    text = "\n".join(lines) + "\n"
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps({"source_sha256": hashlib.sha256(binary).hexdigest(),
                                        "routine": "0x53c765 up to 0x53d2ee", "summary": summary,
                                        "declaration": " ".join(__doc__.split()),
                                        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()},
                                       indent=2) + "\n")
    print(json.dumps(summary))


if __name__ == "__main__":
    main()
