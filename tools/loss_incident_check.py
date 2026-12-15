#!/usr/bin/env python3
"""Original loss incident 0x4a411a(civ, victim) (#566), the routine the Diplomat missions call
after a thief is lost, executed from the unpatched civ2.bak under Unicorn.

The whole routine is executed: the opening (war bit 0x2000 returns; no treaty bit 0x0e raises
the victim's attitude by 20, 0x447160), the victim's questions (INCIDENT boxes, treaty clear
0x454500 / war 0x4545d2, the turn stamp 0x5f7380), the thief's side (WIMPOUT with 0x44729b,
0x448c78 and an attitude draw, INCIDENTTERROR with word bit 0x10, the cascade 0x44af04) and the
senate 0x52588e. The probe records the boxes and the callees that are not ported with their
arguments, so the replay checks the full sequence.

Run unchanged: 0x447160, 0x4545d2, 0x454500 and what they call, 0x566a30. Replaced callees
(UI, network, cascades): 0x47a074, 0x40cef0, 0x40cfc0, 0x490851, 0x45711a (arguments recorded),
0x40cf90 (answers the case's yes/no), 0x44af04, 0x44729b, 0x448c78, 0x52588e (arguments
recorded) and rand() (the case's draws). The vectors
hold synthetic numbers only. The entry is started one byte in (the push of ebp is done by
hand) because the shared stub set hooks the routine's first instruction.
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

ROUTINE, ATTITUDE = 0x4A411A, 0x5F68E8
STAMP, TECHS, TURN, OPTION = 0x5F7380, 0x5F68B8, 0x607648, 0x5D6610
SETTINGS, SCENARIO, GOVERNMENT = 0x607640, 0x5F5E50, 0x5F68BD
# Replaced and recorded with their arguments: the cascades and the senate, which are not ported.
FOLLOWED = {0x44729B: 2, 0x448C78: 2, 0x44AF04: 3, 0x52588E: 2}
# Stubbed by the shared set; only their arguments are added to the record.
NOTICES = {0x490851: "net", 0x45711A: "tell"}
WORDS = (0, 0, 0x02, 0x04, 0x08, 0x0C, 0x0E, 0x10, 0x80, 0x2000, 0x2002, 0x20000, 0x2000E, 0x110,
         0x18, 0x1C, 0x4, 0x8, 0x1A)
BACKS = (0, 0, 0x8, 0x8, 0xC, 0x4, 0x2, 0x18, 0x10, 0x2000, 0x20008)


class Original(sc.Original):
    FIRST_STOP = 3

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        for address in FOLLOWED:
            self.cpu.hook_add(UC_HOOK_CODE, self._follow(address), begin=address, end=address)

    def _stub(self, address, pop):
        base = super()._stub(address, pop)
        if address in NOTICES:
            note = self._note(address)

            def noted(cpu, a, size, user):
                note(cpu, a, size, user)  # the arguments first, then the shared stub pops them
                base(cpu, a, size, user)
            return noted
        if address != 0x40CF90:
            return base

        def hook(cpu, a, size, user):
            base(cpu, a, size, user)  # records the box key, pops, returns 0
            cpu.reg_write(self.ax, self.case["answer"])
        return hook

    def _follow(self, address):
        count = FOLLOWED[address]

        def hook(cpu, _address, _size, _):
            esp = cpu.reg_read(self.sp)
            args = struct.unpack(f"<{count}i", cpu.mem_read(esp + 4, 4 * count))
            self.calls.append(f"{address:x}:" + ":".join(str(a) for a in args))
            ret = struct.unpack("<I", cpu.mem_read(esp, 4))[0]
            cpu.reg_write(self.ax, 0)
            cpu.reg_write(self.sp, esp + 4)
            cpu.reg_write(self.ip, ret)
        return hook

    def _note(self, address):
        def hook(cpu, _address, _size, _):
            args = struct.unpack("<4i", cpu.mem_read(cpu.reg_read(self.sp) + 4, 16))
            if address == 0x490851:
                self.calls.append(f"net:{args[0]:x}")
            else:
                self.calls.append(f"tell:{args[0]:x}:{args[2]}:{args[3]}")
        return hook

    def run(self, civ, victim):
        self.items, self.greyed, self.calls, self.dispatched = [], [], [], []
        self.stopped, self.draws_used = None, 0
        # `push ebp` by hand: the stub set hooks the routine's first instruction.
        frame = struct.pack("<II", 0, sc.SENTINEL) + struct.pack("<ii", civ, victim)
        self.cpu.mem_write(0x10F000, frame)
        self.cpu.reg_write(self.sp, 0x10F000)
        self.cpu.reg_write(self.bp, 0)
        self.cpu.emu_start(ROUTINE + 1, sc.SENTINEL, count=3_000_000)


def random_case(rng):
    civ, victim = rng.sample(range(1, 8), 2)
    return {"civ": civ, "victim": victim, "word": rng.choice(WORDS), "back": rng.choice(BACKS),
            "attitude": rng.choice((0, 10, 79, 80, 99, 100)),
            "draws": [rng.randrange(32768) for _ in range(2)],
            "human": rng.choice((0, 1 << civ, 1 << civ, 1 << victim, 0xFF)),
            "answer": rng.choice((0, 1)), "net": rng.choice((0, 0, 2, 3)),
            "battle": rng.choice((0, 0, 0, 1)), "gov": rng.choice((0, 3, 4, 5, 6)),
            "active": rng.randrange(1, 8), "option": rng.choice((0, 2, 2)),
            "techs": [rng.randrange(0, 90), rng.randrange(0, 90)],
            "turn": rng.randrange(1, 500),
            "settings": rng.choice((0, 0x80)), "scenario": rng.choice((0, 1)),
            "pick": -1}


def run_case(o, case):
    o.reset()
    civ, victim = case["civ"], case["victim"]
    o.w(sc.HUMAN_MASK, case["human"], "<B")
    o.w(sc.NET_MODE, case["net"], "<B")
    o.w(sc.BATTLE, case["battle"], "<h")
    o.w(sc.ACTIVE_CIV, case["active"], "<i")
    o.w(OPTION, case["option"], "<i")
    o.w(TURN, case["turn"], "<h")
    o.w(SETTINGS, case["settings"], "<H")
    o.w(SCENARIO, case["scenario"], "<H")
    for a in range(8):
        for b in range(8):
            o.w(sc.TREATY + a * sc.CIV_STRIDE + 4 * b, 0, "<I")
            o.w(ATTITUDE + a * sc.CIV_STRIDE + b, 0, "<B")
            o.w(STAMP + a * sc.CIV_STRIDE + 2 * b, 0, "<H")
    o.w(sc.TREATY + victim * sc.CIV_STRIDE + 4 * civ, case["word"], "<I")
    o.w(sc.TREATY + civ * sc.CIV_STRIDE + 4 * victim, case["back"], "<I")
    o.w(ATTITUDE + victim * sc.CIV_STRIDE + civ, case["attitude"], "<B")
    o.w(GOVERNMENT + civ * sc.CIV_STRIDE, case["gov"], "<B")
    o.w(TECHS + civ * sc.CIV_STRIDE, case["techs"][0], "<B")
    o.w(TECHS + victim * sc.CIV_STRIDE, case["techs"][1], "<B")
    o.case = case
    o.run(civ, victim)
    return {
        "calls": list(o.calls), "word": o.r(sc.TREATY + victim * sc.CIV_STRIDE + 4 * civ, "<I"),
        "back": o.r(sc.TREATY + civ * sc.CIV_STRIDE + 4 * victim, "<I"),
        "attitude": o.r(ATTITUDE + victim * sc.CIV_STRIDE + civ, "<B"),
        "stamp": o.r(STAMP + victim * sc.CIV_STRIDE + 2 * civ, "<H"),
        "draws": o.draws_used,
    }


def encode(case, result):
    calls = "+".join(result["calls"]).replace(" ", "_") or "-"
    return (f"{case['civ']} {case['victim']} {case['word']:x} {case['back']:x} "
            f"{case['attitude']} {case['human']:x} {case['net']} {case['battle']} {case['gov']} "
            f"{case['active']} {case['option']} {case['techs'][0]},{case['techs'][1]} "
            f"{case['turn']} {case['settings']:x} {case['scenario']} "
            f"{case['draws'][0]},{case['draws'][1]} {case['answer']} -> "
            f"{result['word']:x} {result['back']:x} {result['attitude']} {result['stamp']} "
            f"{result['draws']} {calls}")


HEADER = ("# civ victim word(victim>civ,hex) back(civ>victim,hex) attitude(victim towards civ) "
          "human(hex) net battle gov(civ) active option(0x5d6610) techs(civ,victim) turn "
          "settings(hex) scenario draws(rand) answer -> word back attitude stamp(turn stamp "
          "victim/civ) draws_used calls(boxes and the callees not ported, in order)\n")


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--home", default=os.environ.get("CIVTOT_HOME"))
    p.add_argument("--count", type=int, default=1500)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    if not a.home:
        p.error("set CIVTOT_HOME or pass --home")
    binary = (Path(a.home) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(5666)
    lines, opening = [], 0
    for _ in range(a.count):
        case = random_case(rng)
        result = run_case(o, case)
        opening += not result["calls"]
        lines.append(encode(case, result))
    text = HEADER + "\n".join(lines) + "\n"
    report = {
        "source": "civ2.bak", "source_sha256": hashlib.sha256(binary).hexdigest(),
        "routine": "0x4a411a (loss incident)", "cases": a.count,
        "ended_without_callee": opening, "declaration": " ".join(__doc__.split()), "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
    }
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report))


if __name__ == "__main__":
    main()
