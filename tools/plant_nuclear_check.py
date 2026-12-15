#!/usr/bin/env python3
"""Original Plant Nuclear Device mission (#566): the handler 0x4a7247 of the Diplomat mission
routine 0x4a53ab(unit, city), executed from the unpatched civ2.bak under Unicorn.

As tools/poison_check.py (whose worlds, stubs and case generator it reuses) the whole routine
runs from its first instruction: a human's menu pick of mission 5 reaches the handler. The
handler does the following, all run natively here:

* 0x6031b8 (the network/battle word) must be 0: otherwise the mission ends silently;
* the yes/no box 0x40cf90 (answered from the case) must say 1;
* the escape pre-check 0x4a4bda(unit, victim) three times, and a fourth time when the city
  holds the Palace (improvement 1): any of them that catches the thief ends the mission;
* the detonation 0x540a13(thief civ, city x, city y, 0): recorded here as `nuke:civ:x:y:flag`
  (the blast is the subject of tools/nuclear_check.py);
* with the thief civ's government byte not 4: one draw `rand() % n` (n = 2, 4 for a veteran
  thief, no draw when n - 1 is 0) and, on 0, every other civ's attitude towards the thief goes
  to 100 (0x447160) and the thief makes war on it (0x4545d2(thief, civ, 0x2000));
* the notices 0x4a9a60/0x4f0910 (recorded).

Replaced callees: as in sabotage_check, plus 0x540a13 and the yes/no box 0x40cf90 (answered
from the case). The vectors hold synthetic numbers only.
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
import sabotage_check as sb  # noqa: E402
import steal_tech_check as sc  # noqa: E402

CITIES, CITY_SLOT = sc.CITIES, sc.CITY_SLOT
NUKE, YES_NO, ATTITUDE, GOVERNMENT_AT = 0x540A13, 0x40CF90, 0x5F68E8, 0x15
PLANT = 5
NOTICE = 0x4A9A60


class Original(sb.Original):
    """The sabotage probe's CPU: Plant Nuclear Device runs, Incite a Revolt stops."""

    FIRST_STOP = 6

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.cpu.hook_add(UC_HOOK_CODE, self._nuke, begin=NUKE, end=NUKE)
        self.cpu.hook_add(UC_HOOK_CODE, self._notice, begin=NOTICE, end=NOTICE)

    def _nuke(self, cpu, _address, _size, _):
        esp = cpu.reg_read(self.sp)
        args = struct.unpack("<4i", cpu.mem_read(esp + 4, 16))
        self.calls.append("nuke:" + ":".join(map(str, args)))
        ret = struct.unpack("<I", cpu.mem_read(esp, 4))[0]
        cpu.reg_write(self.ax, 1)
        cpu.reg_write(self.sp, esp + 4)
        cpu.reg_write(self.ip, ret)

    def _notice(self, cpu, _address, _size, _):
        esp = cpu.reg_read(self.sp)
        args = struct.unpack("<3i", cpu.mem_read(esp + 4, 12))
        self.calls.append(f"notice:{args[0]:#x}:{args[2]}")
        ret = struct.unpack("<I", cpu.mem_read(esp, 4))[0]
        cpu.reg_write(self.ax, 0)
        cpu.reg_write(self.sp, esp + 4)
        cpu.reg_write(self.ip, ret)

    def _stub(self, address, pop):
        base = super()._stub(address, pop)
        if address != YES_NO:
            return base

        def hook(cpu, _address, _size, user):
            base(cpu, _address, _size, user)
            cpu.reg_write(self.ax, self.case["yes"])
        return hook


def random_case(rng, worlds):
    case = sb.random_case(rng, worlds)
    case["pick"] = rng.choice((5, 5, 5, 5, 5, 5, 5, 0, 3, 4))
    if rng.random() < 0.85:
        case["type"] = sc.SPY
    if rng.random() < 0.85:  # the thief's civ is a human's and on screen: the menu opens
        case["human"] |= 1 << case["civ"]
        case["active"] = case["civ"]
        case["net"] = rng.choice((0, 1, 2))
    techs = bytearray(case["thief_techs"])
    if rng.random() < 0.8:  # the technologies the menu item reads (0x3a and 0x49 in the mask)
        for tech in (0x3A, 0x49):
            techs[tech // 8] |= 1 << (tech % 8)
    case["thief_techs"] = bytes(techs)
    case["manhattan"] = rng.choice((4, 4, 4, 4, -1))
    case["yes"] = rng.choice((1, 1, 1, 1, 0, 2))
    case["battle"] = rng.choice((0, 0, 0, 0, 0, 1, 3))
    case["thief_gov"] = rng.choice((0, 1, 2, 3, 4, 4, 5, 6, 7))
    case["words"] = {i: (rng.choice((0, 0, 2, 0x2000, 0x80, 0x0E, 0x100)),
                         rng.choice((0, 0, 4, 0x2000, 0x10)))
                     for i in range(1, 8) if i not in (case["civ"], case["owner"])}
    case["attitudes"] = {i: rng.choice((0, 20, 50, 99, 100)) for i in range(1, 8)
                         if i != case["civ"]}
    # The first draws belong to the pre-checks: keep a spread of small and large values.
    return case


def setup(o, case, worlds):
    sc.setup(o, case, worlds)
    civ = case["civ"]
    o.w(sc.CIVS + civ * sc.CIV_STRIDE + GOVERNMENT_AT, case["thief_gov"], "<B")
    for i, (out, back) in case["words"].items():
        o.w(sc.TREATY + civ * sc.CIV_STRIDE + 4 * i, out, "<I")
        o.w(sc.TREATY + i * sc.CIV_STRIDE + 4 * civ, back, "<I")
    for i, value in case["attitudes"].items():
        o.w(ATTITUDE + sc.CIV_STRIDE * i + civ, value, "<B")


def run_case(o, case, worlds):
    setup(o, case, worlds)
    o.case = case
    o.call(sc.dc.MISSION, sc.THIEF_SLOT, CITY_SLOT)
    civ, owner = case["civ"], case["owner"]
    unit = sc.UNITS + 40 * sc.THIEF_SLOT
    words = {i: (o.r(sc.TREATY + civ * sc.CIV_STRIDE + 4 * i, "<I"),
                 o.r(sc.TREATY + i * sc.CIV_STRIDE + 4 * civ, "<I"),
                 o.r(ATTITUDE + sc.CIV_STRIDE * i + civ, "<B"))
             for i in range(1, 8) if i != civ}
    return {
        "items": list(o.items), "dispatched": list(o.dispatched), "stopped": o.stopped,
        "calls": list(o.calls), "draws": o.draws_used,
        "treaty": o.r(sc.TREATY + civ * sc.CIV_STRIDE + 4 * owner, "<I"),
        "back": o.r(sc.TREATY + owner * sc.CIV_STRIDE + 4 * civ, "<I"),
        "spent": o.r(unit + 0x0A, "<B"), "x": o.r(unit, "<h"), "y": o.r(unit + 2, "<h"),
        "word": o.r(unit + 6, "<H"),
        "flags": o.r(CITIES + 92 * CITY_SLOT + 6, "<I"), "words": words,
    }


def encode(case, result, worlds):
    left, right = sc.encode(case, result, worlds).split(" -> ")
    extra = " ".join((
        str(case["yes"]), str(case["battle"]), str(case["thief_gov"]),
        "+".join(f"{i}:{a:x}:{b:x}" for i, (a, b) in sorted(case["words"].items())) or "-",
        "+".join(f"{i}:{v}" for i, v in sorted(case["attitudes"].items()))))
    tail = "+".join(f"{i}:{a:x}:{b:x}:{c}" for i, (a, b, c) in sorted(result["words"].items()))
    return f"{left} {extra} -> {right} {tail}"


HEADER = sc.HEADER.replace("barb_option ->", "barb_option yes battle thief_gov "
                           "other_words(civ:out:back, hex) attitudes(civ:value) ->"
                           ).replace("city_flags(hex) calls", "city_flags(hex) calls "
                                     "words_after(civ:out:back:attitude)")


def run(binary, count, seed=5665):
    o = Original(binary)
    rng = random.Random(seed)
    worlds = [sc.make_world(rng) for _ in range(sc.WORLDS)]
    lines = [HEADER] + [sc.world_line(i, w) for i, w in enumerate(worlds)]
    summary = {"cases": count, "reached": 0, "refused_battle": 0, "declined": 0, "caught": 0,
               "detonated": 0, "war": 0, "palace": 0}
    for _ in range(count):
        case = random_case(rng, worlds)
        result = run_case(o, case, worlds)
        calls, d = result["calls"], result["dispatched"]
        if d and d[-1] == PLANT:
            summary["reached"] += 1
            if case["battle"]:
                summary["refused_battle"] += 1
            elif any(c.startswith("nuke:") for c in calls):
                summary["detonated"] += 1
                summary["war"] += any(w[0] & 0x2000 for w in result["words"].values())
            elif case["yes"] != 1:
                summary["declined"] += 1
            else:
                summary["caught"] += 1
            summary["palace"] += int(case["palace"])
        lines.append(encode(case, result, worlds))
    return lines, summary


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
    lines, summary = run(binary, a.count)
    text = "\n".join(lines) + "\n"
    report = {
        "source": "civ2.bak",
        "source_sha256": hashlib.sha256(binary).hexdigest(),
        "routine": "0x4a7247 (Plant Nuclear Device) inside 0x4a53ab",
        "executed_unchanged": ["0x4a4bda", "0x4a46c6", "0x447160", "0x4545d2", "0x43002e",
                               "0x42fffc/0x435dd0/0x566dad", "0x4a4c7f"],
        "replaced": {
            "0x540a13": "the nuclear detonation (recorded as nuke:civ:x:y:flag)",
            "0x40cf90": "the yes/no box (answered from the case)",
            "0x4a9a60/0x4f0910": "notices (recorded)",
            "0x569afe/0x56cddc": "unit placement and movement exhaustion",
            "0x56a8c2/0x56c652": "unit deletion (recorded)",
            "0x5b11d0": "CRT rand() answered from the case's draws",
            "0x4a411a": "the loss incident, recorded as incident:thief:victim (inherited from "
                        "tools/steal_tech_check.py; it appears in the contexts the routine "
                        "dispatches to other missions, not in Plant Nuclear itself)",
        },
        "summary": summary,
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
    }
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(summary))


if __name__ == "__main__":
    main()
