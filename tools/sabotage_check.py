#!/usr/bin/env python3
"""Original Industrial Sabotage mission (#566): the handler 0x4a67b2 of the Diplomat mission
routine 0x4a53ab(unit, city), with the Spy escape 0x4a46c6 it ends in, executed from the
unpatched civ2.bak under Unicorn.

Like tools/steal_tech_check.py (whose case generator, world tables and stubs it reuses) the
whole routine runs from its first instruction, so a human's menu pick of mission 3 and a
computer's choice, including the computer Steal Technology's redirect to this mission, are
both covered. The handler does the following, all run natively here:

* 0x4a4c7f(thief, victim): the INCIDENT question of a human civ under a treaty bit 0xe;
* the random target: start = rand() % 40, then idx = (i + start) % 40 for i in 0..40, skipping
  0, 1 and 0x11, the first improvement the city has (0x43002e; ids 1..35 only) - none leaves
  the target 0, the city's production;
* a human Spy (not in a network game) with a target above 0 is asked 0x41f290: negative ends
  the mission, 1 opens the improvement list (0x40cf20 .., a menu, not run: the run stops
  there), 0 goes on at random;
* in the random mode (0) with a shield box (city +0x1e) above 0, a count n = 2, +1 for a Spy,
  +1 for a veteran is made and rand() % n == 0 (drawn when n > 1) turns the target into the
  production;
* the effect: target 0 clears the shield box; any other target clears the improvement bit
  (0x4300af) - and the tile, window and notice routines (0x467d19, 0x4ee094, 0x490851) are
  recorded;
* the escape 0x4a46c6(unit, mode, victim) with the mode 0.

Replaced callees: as in steal_tech_check (dialogs, the three questions, the grant, the
incident routine, unit placement and exhaustion, deletions, CRT rand() from the case's draws),
plus the window refresh 0x4ee094, recorded. Run unchanged: 0x43002e, 0x4300af, 0x566e4f,
0x4a4c7f, 0x4a46c6, the nearest city 0x42fffc, the menu and dispatch, the first two missions.
The Steal Technology handler runs too, for the redirect. The vectors hold synthetic numbers
only.
"""

import argparse
import hashlib
import json
import os
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import steal_tech_check as sc  # noqa: E402

CITIES, CITY_SLOT = sc.CITIES, sc.CITY_SLOT
IMPROVEMENTS_AT, SHIELD_BOX_AT = 0x36, 0x1E
LIST_STOP = 0x4A69B4  # the human Spy's improvement list: recorded, not run
THISCALL = {**sc.THISCALL, 0x4EE094: 4}


class Original(sc.Original):
    """The steal probe's CPU: Industrial Sabotage runs, the list stops the run."""

    FIRST_STOP = 4
    THISCALL = THISCALL

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.cpu.hook_add(UC_HOOK_CODE, self._stop(LIST_STOP), begin=LIST_STOP, end=LIST_STOP)

    def _stub(self, address, pop):
        base = super()._stub(address, pop)
        if address not in (0x467D19, 0x490851, 0x4EE094):
            return base

        def hook(cpu, _address, _size, user):
            import struct
            esp = cpu.reg_read(self.sp)
            args = struct.unpack("<2i", cpu.mem_read(esp + 4, 8))
            name = {0x467D19: "tile", 0x490851: "notice", 0x4EE094: "window"}[address]
            self.calls.append(f"{name}:{args[0]}" + (f":{args[1]}" if name == "tile" else ""))
            base(cpu, _address, _size, user)
        return hook


def random_case(rng, worlds):
    case = sc.random_case(rng, worlds)
    case["pick"] = rng.choice((3, 3, 3, 3, 3, 3, 0, 1, 2))
    # Often a computer thief: its choice (or the steal redirect) reaches the handler.
    # Bits 36..39 (byte 4's high nibble) are set too: the original never offers them.
    case["buildings"] = bytes(
        rng.choice((0, 0, 0xFF, rng.randint(0, 255))) if rng.random() < 0.7 else 0
        for _ in range(5)
    )
    case["shield_box"] = rng.choice((0, 0, 1, rng.randint(1, 600)))
    case["specific"] = rng.choice((-1, 0, 0, 0, 0, 1))
    return case


def run_case(o, case, worlds):
    # The steal probe's setup, then the sabotage inputs.
    import struct
    sc.setup(o, case, worlds)
    base = CITIES + 92 * CITY_SLOT
    o.cpu.mem_write(base + IMPROVEMENTS_AT, case["buildings"])
    o.w(base + SHIELD_BOX_AT, case["shield_box"], "<H")
    o.case = case
    o.call(sc.dc.MISSION, sc.THIEF_SLOT, CITY_SLOT)
    civ, owner = case["civ"], case["owner"]
    unit = sc.UNITS + 40 * sc.THIEF_SLOT
    return {
        "items": list(o.items), "dispatched": list(o.dispatched), "stopped": o.stopped,
        "calls": list(o.calls), "draws": o.draws_used,
        "treaty": o.r(sc.TREATY + civ * sc.CIV_STRIDE + 4 * owner, "<I"),
        "back": o.r(sc.TREATY + owner * sc.CIV_STRIDE + 4 * civ, "<I"),
        "spent": o.r(unit + 0x0A, "<B"), "x": o.r(unit, "<h"), "y": o.r(unit + 2, "<h"),
        "word": o.r(unit + 6, "<H"),
        "flags": o.r(base + 6, "<I"),
        "buildings": bytes(o.cpu.mem_read(base + IMPROVEMENTS_AT, 5)),
        "shield_box": o.r(base + SHIELD_BOX_AT, "<H"),
    }


def encode(case, result, worlds):
    left, right = sc.encode(case, result, worlds).split(" -> ")
    left += f" {case['buildings'].hex()} {case['shield_box']}"
    items, dispatched, stopped, draws, treaty, back, spent, x, y, word, flags, calls = \
        right.split(" ")
    right = " ".join((items, dispatched, stopped, draws, treaty, back, spent, x, y, word,
                      flags, calls, result["buildings"].hex(), str(result["shield_box"])))
    return f"{left} -> {right}"


HEADER = sc.HEADER.replace("barb_option ->", "barb_option buildings(hex) shield_box ->").replace(
    "city_flags(hex) calls", "city_flags(hex) calls buildings_after(hex) shield_box_after")


def run(binary, count, seed=5663):
    o = Original(binary)
    rng = random.Random(seed)
    worlds = [sc.make_world(rng) for _ in range(sc.WORLDS)]
    lines = [HEADER] + [sc.world_line(i, w) for i, w in enumerate(worlds)]
    summary = {"cases": count, "human": 0, "computer": 0, "reached": 0, "improvement": 0,
               "production": 0, "redirected_from_steal": 0, "asked": 0, "list": 0,
               "escaped": 0, "lost": 0}
    for _ in range(count):
        case = random_case(rng, worlds)
        result = run_case(o, case, worlds)
        calls, d = result["calls"], result["dispatched"]
        summary["human" if result["items"] else "computer"] += 1
        if d and d[-1] == 3:
            summary["reached"] += 1
        if d[:1] == [2] and d[-1:] == [3]:
            summary["redirected_from_steal"] += 1
        if result["buildings"] != case["buildings"]:
            summary["improvement"] += 1
        if result["shield_box"] != case["shield_box"]:
            summary["production"] += 1
        if any(c.startswith("ask:") for c in calls):
            summary["asked"] += 1
        if result["stopped"] == LIST_STOP:
            summary["list"] += 1
        if any(c.startswith("place:") for c in calls):
            summary["escaped"] += 1
        if any(c.startswith("incident:") for c in calls):
            summary["lost"] += 1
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
        "routine": "0x4a67b2 (Industrial Sabotage) inside 0x4a53ab, with 0x4a46c6",
        "executed_unchanged": ["0x43002e", "0x4300af", "0x566e4f", "0x4a4c7f", "0x4a4bda",
                               "0x4a46c6", "0x42fffc/0x435dd0/0x566dad", "0x4545d2",
                               "0x4a5f29 (the steal redirect)", "0x4a5bc7", "0x4a5d7c"],
        "replaced": {
            "0x41b190/0x411c20/0x41f290": "the INCIDENT, STEALHARD and sabotage-target "
                                          "questions, answered from the case",
            "0x49dedf/0x4a411a": "the technology grant and the incident routine (recorded)",
            "0x569afe/0x56cddc": "unit placement and movement exhaustion",
            "0x56a8c2/0x56c652": "unit deletion (recorded)",
            "0x467d19/0x4ee094/0x490851": "the tile refresh, the city window refresh and "
                                          "the notice (recorded)",
            "0x5b11d0": "CRT rand() answered from the case's draws",
            "0x40cf20 (list)": "the human Spy's improvement list (the run stops there)",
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
