#!/usr/bin/env python3
"""Original Diplomat mission routine (#566): 0x4a53ab(unit, city), which the move routine
0x54c69b calls at 0x54d0ef for a land unit of role 6 (Diplomat, Spy) whose step ends on a
city of another civ, executed from the unpatched civ2.bak under Unicorn.

The routine first marks contact (0x4545d2(civ, owner, 1), run unchanged). For the human
whose turn is on screen it builds the "Spy Options" menu (Game.txt @SPYOPTIONS: Establish
Embassy, Investigate City, Steal Technology, Industrial Sabotage, Poison Water Supply,
Plant Nuclear Device, Incite a Revolt) and dispatches the pick; for any other civ (or with
a battle in progress) it chooses the mission itself. This probe records the menu (item ids
and the greyed ones), the mission dispatched, and executes the first two missions to the
end: Establish Embassy (case 0x4a5bc7) and Investigate City (case 0x4a5d7c). The other
missions' entries are recorded and the emulation stops there (not ported yet).

Original callees run unchanged: the treaty setter 0x4545d2, the improvement test 0x43002e
and the after-mission routine 0x4a46c6 (reached by a Diplomat's investigation, which
returns before its Spy-only escape). Replaced callees (declared in the report): the menu
dialog object (0x557b4b, 0x40cf20, 0x5590e8, 0x5590c4, 0x559254 records the item id,
0x558d3b records a greyed item, 0x409580 answers the case's pick or -1, 0x55822a), text,
picture, sound and network helpers (UI), the wonder tests 0x444a61/0x444a28 and the advance
test 0x49c820 (answered from the case), the CRT rand() 0x5b11d0 (answered from the case's
draws), the embassy report 0x426f3e, the city window 0x4eabed, the message box 0x40cf90
(its key recorded) and the unit deletions 0x56a8c2/0x56c652 (recorded). The vectors hold
synthetic numbers only.
"""

import argparse
import hashlib
import json
import os
import random
import struct
from pathlib import Path

UNITS, TYPES, CITIES, CIVS = 0x607C58, 0x5F4700, 0x5FD150, 0x5F68A8
CIV_STRIDE = 0xD14
TREATY = 0x5F68C8  # + civ * CIV_STRIDE + other * 4
HUMAN_MASK, ACTIVE_CIV, NET_MODE = 0x60765B, 0x67A6E0, 0x607652
BATTLE, DIFFICULTY, BARB_OPTION, ONE_MOVE = 0x6031B8, 0x607658, 0x607782, 0x5F5EB8
UNIT_COUNT = 0x607666
UNIT_SLOT, CITY_SLOT = 0, 3
DIPLOMAT, SPY = 0x2E, 0x2F
SENTINEL = 0x100000
MISSION = 0x4A53AB
DISPATCH = 0x4A7E44
HANDLERS = [0x4A5BC7, 0x4A5D7C, 0x4A5F29, 0x4A67B2, 0x4A7053, 0x4A7247, 0x4A7596, 0x4A7BFE]
CDECL = [
    0x40CEF0, 0x41F4B8, 0x40CFC0, 0x48F0F6, 0x48F1DA, 0x409520, 0x48F1FB, 0x4866DC,
    0x486659, 0x486300, 0x45A4B0, 0x426F3E, 0x47A074, 0x40CF90, 0x4F0910, 0x45711A,
    0x42095E, 0x5B11D0, 0x444A61, 0x444A28, 0x49C820, 0x56A8C2, 0x56C652, 0x467D19,
    0x490851, 0x4094D0, 0x4094F0,
]
THISCALL = {0x557B4B: 4, 0x40CF20: 8, 0x5590E8: 12, 0x5590C4: 4, 0x559254: 12,
            0x558D3B: 8, 0x409580: 4, 0x55822A: 0, 0x4EABED: 4}
TREATY_BITS = (0x1, 0x2, 0x4, 0x8, 0x10, 0x80, 0x2000, 0x1000000)


class Original:
    def __init__(self, binary):
        from unicorn import Uc, UC_ARCH_X86, UC_MODE_32, UC_HOOK_CODE
        from unicorn.x86_const import UC_X86_REG_ESP, UC_X86_REG_EIP, UC_X86_REG_EAX
        from unicorn.x86_const import UC_X86_REG_EBP
        self.sp, self.ip, self.ax, self.bp = (UC_X86_REG_ESP, UC_X86_REG_EIP,
                                              UC_X86_REG_EAX, UC_X86_REG_EBP)
        cpu = self.cpu = Uc(UC_ARCH_X86, UC_MODE_32)
        cpu.mem_map(0, 0x1000)  # FS:[0] exception chain
        cpu.mem_map(0x400000, 0x400000)
        cpu.mem_map(0x100000, 0x10000)
        pe = struct.unpack_from("<I", binary, 0x3C)[0]
        count = struct.unpack_from("<H", binary, pe + 6)[0]
        optional = struct.unpack_from("<H", binary, pe + 20)[0]
        for i in range(count):
            offset = pe + 24 + optional + 40 * i
            _, address, size, raw = struct.unpack_from("<IIII", binary, offset + 8)
            if size and address < 0x400000:
                cpu.mem_write(0x400000 + address, binary[raw:raw + size])
        self.pristine = bytes(cpu.mem_read(0x400000, 0x400000))
        self.case = None
        for address in CDECL:
            cpu.hook_add(UC_HOOK_CODE, self._stub(address, 0), begin=address, end=address)
        for address, pop in THISCALL.items():
            cpu.hook_add(UC_HOOK_CODE, self._stub(address, pop), begin=address, end=address)
        cpu.hook_add(UC_HOOK_CODE, self._dispatch, begin=DISPATCH, end=DISPATCH)
        for case, address in enumerate(HANDLERS[2:], 2):
            cpu.hook_add(UC_HOOK_CODE, self._stop(case), begin=address, end=address)

    def _dispatch(self, cpu, _address, _size, _):
        ebp = cpu.reg_read(self.bp)
        self.dispatched.append(struct.unpack("<i", cpu.mem_read(ebp - 0x784, 4))[0])

    def _stop(self, case):
        def hook(cpu, _address, _size, _):
            self.stopped = case
            cpu.emu_stop()
        return hook

    def _string(self, address):
        data = bytes(self.cpu.mem_read(address, 32))
        return data.split(b"\0")[0].decode("latin-1")

    def _stub(self, address, pop):
        def hook(cpu, _address, _size, _):
            esp = cpu.reg_read(self.sp)
            args = struct.unpack("<5i", cpu.mem_read(esp + 4, 20))
            c = self.case
            result = 0
            if address == 0x557B4B:
                cpu.mem_write(cpu.reg_read(self.cx), bytes(0x600))
            elif address == 0x559254:
                self.items.append(args[1])
            elif address == 0x558D3B:
                self.greyed.append(args[0])
            elif address == 0x409580:
                result = c["pick"] if c["pick"] in self.items else -1
            elif address == 0x5B11D0:
                result = c["draws"][self.draws_used % len(c["draws"])]
                self.draws_used += 1
            elif address == 0x444A61:
                result = int(args[1] == 0x18 and c["marco"])
            elif address == 0x444A28:
                result = c["manhattan"] if args[0] == 0x17 else -1
            elif address == 0x49C820:
                result = int((args[0], args[1]) in c["techs"])
            elif address == 0x426F3E:
                self.calls.append(f"report:{args[0]}:{args[1]}")
            elif address == 0x4EABED:
                self.calls.append(f"window:{args[0]}")
            elif address == 0x40CF90:
                self.calls.append(f"box:{self._string(args[0])}")
            elif address == 0x4F0910:
                self.calls.append(f"net:{args[0]:#x}")
            elif address in (0x56A8C2, 0x56C652):
                self.calls.append(f"delete:{args[0]}")
            elif address == 0x486659:
                result = 0
            elif address in (0x40CFC0, 0x47A074, 0x42095E):
                result = 0x700000
            cpu.reg_write(self.ax, result & 0xFFFFFFFF)
            ret = struct.unpack("<I", cpu.mem_read(esp, 4))[0]
            cpu.reg_write(self.sp, esp + 4 + pop)
            cpu.reg_write(self.ip, ret)
        return hook

    @property
    def cx(self):
        from unicorn.x86_const import UC_X86_REG_ECX
        return UC_X86_REG_ECX

    def reset(self):
        self.cpu.mem_write(0x400000, self.pristine)

    def w(self, address, value, fmt):
        self.cpu.mem_write(address, struct.pack(fmt, value))

    def r(self, address, fmt):
        return struct.unpack(fmt, self.cpu.mem_read(address, struct.calcsize(fmt)))[0]

    def call(self, routine, *args):
        self.items, self.greyed, self.calls, self.dispatched = [], [], [], []
        self.stopped, self.draws_used = None, 0
        frame = struct.pack("<I", SENTINEL) + b"".join(struct.pack("<i", a) for a in args)
        self.cpu.mem_write(0x10F000, frame)
        self.cpu.reg_write(self.sp, 0x10F000)
        self.cpu.emu_start(routine, SENTINEL, count=2_000_000)
        assert self.stopped is not None or self.cpu.reg_read(self.ip) == SENTINEL, \
            f"{routine:#x} did not return"


def random_case(rng):
    civ = rng.randint(1, 7)
    owner = rng.choice([o for o in range(8) if o != civ])
    human = rng.randint(0, 255) | (1 << civ if rng.random() < 0.7 else 0)
    if rng.random() < 0.3:
        human |= 1 << owner
    active = civ if rng.random() < 0.85 else rng.randint(0, 7)
    techs = {(c, t) for c in (civ, owner) for t in (0x49, 0x3A) if rng.random() < 0.6}
    units = []
    for _ in range(rng.choice((0, 0, 1, 2, 3))):
        units.append((rng.choice((1, 2, 3)), rng.choice((0, 0, 1))))
    flags = 0
    for bit in (0x08, 0x400000, 0x20000, 0x01, 0x80):
        if rng.random() < 0.3:
            flags |= bit
    return {
        "civ": civ, "owner": owner, "human": human & 0xFF, "active": active,
        "battle": int(rng.random() < 0.05), "type": rng.choice((DIPLOMAT, SPY)),
        "treaty": sum(b for b in TREATY_BITS if rng.random() < 0.25),
        "back": sum(b for b in TREATY_BITS if rng.random() < 0.25),
        "marco": rng.random() < 0.15, "techs": techs,
        "manhattan": rng.choice((-1, -1, 4)), "size": rng.choice((1, 1, 2, 3, 6, 12)),
        "flags": flags, "palace": rng.random() < 0.3, "barb_option": rng.choice((0, 1)),
        "units": units, "difficulty": rng.randint(0, 5),
        "owner_word": rng.randint(0, 9), "owner_gov": rng.randint(0, 7),
        "spent": rng.randint(0, 5),
        "draws": [rng.randint(0, 0x7FFF) for _ in range(4)],
        "pick": rng.choice((-1, 0, 0, 1, 1, 2, 3, 4, 5, 6)),
    }


def setup(o, case):
    o.reset()
    o.w(BATTLE, case["battle"], "<h")
    o.w(HUMAN_MASK, case["human"], "<B")
    o.w(ACTIVE_CIV, case["active"], "<i")
    o.w(NET_MODE, 0, "<B")
    o.w(DIFFICULTY, case["difficulty"], "<B")
    o.w(BARB_OPTION, case["barb_option"], "<B")
    o.w(ONE_MOVE, 3, "<B")
    for a in range(8):
        for b in range(8):
            o.w(TREATY + a * CIV_STRIDE + 4 * b, 0, "<I")
    civ, owner = case["civ"], case["owner"]
    o.w(TREATY + civ * CIV_STRIDE + 4 * owner, case["treaty"], "<I")
    o.w(TREATY + owner * CIV_STRIDE + 4 * civ, case["back"], "<I")
    o.w(CIVS + owner * CIV_STRIDE + 0x1C, case["owner_word"], "<h")
    o.w(CIVS + owner * CIV_STRIDE + 0x15, case["owner_gov"], "<B")
    for t in (1, 2, 3, DIPLOMAT, SPY):
        o.cpu.mem_write(TYPES + 40 * t, bytes(40))
        o.w(TYPES + 40 * t + 0x12, 6 if t in (DIPLOMAT, SPY) else 1, "<b")
    for t, minus in zip((1, 2, 3), (0, 1, 0)):
        o.w(TYPES + 40 * t + 0x18, -1 if minus else 0, "<i")
    if any(u[1] for u in case["units"]):
        for t, minus in case["units"]:
            o.w(TYPES + 40 * t + 0x18, -1 if minus else 0, "<i")
    o.cpu.mem_write(UNITS, bytes(40 * 8))
    unit = bytearray(40)
    struct.pack_into("<hhh", unit, 0, 10, 10, 0)
    unit[8], unit[9], unit[0x0A] = case["type"], civ, case["spent"]
    struct.pack_into("<I", unit, 0x1E, 101)
    o.cpu.mem_write(UNITS + 40 * UNIT_SLOT, bytes(unit))
    for i, (t, _) in enumerate(case["units"], 1):
        rec = bytearray(40)
        struct.pack_into("<hhh", rec, 0, 12, 10, 0)
        rec[8], rec[9] = t, owner
        struct.pack_into("<I", rec, 0x1E, 200 + i)
        o.cpu.mem_write(UNITS + 40 * i, bytes(rec))
    o.w(UNIT_COUNT, 1 + len(case["units"]), "<h")
    o.cpu.mem_write(CITIES, bytes(92 * 8))
    rec = bytearray(92)
    struct.pack_into("<hhh", rec, 0, 12, 10, 0)
    struct.pack_into("<I", rec, 6, case["flags"])
    rec[0x0A], rec[0x0B] = owner, case["size"]
    if case["palace"]:
        rec[0x36] |= 1 << 1
    o.cpu.mem_write(CITIES + 92 * CITY_SLOT, bytes(rec))


def run_case(o, case):
    setup(o, case)
    o.case = case
    o.call(MISSION, UNIT_SLOT, CITY_SLOT)
    civ, owner = case["civ"], case["owner"]
    return {
        "items": list(o.items), "greyed": list(o.greyed), "dispatched": list(o.dispatched),
        "stopped": o.stopped, "calls": list(o.calls), "draws": o.draws_used,
        "treaty": o.r(TREATY + civ * CIV_STRIDE + 4 * owner, "<I"),
        "back": o.r(TREATY + owner * CIV_STRIDE + 4 * civ, "<I"),
        "spent": o.r(UNITS + 40 * UNIT_SLOT + 0x0A, "<B"),
        "flags": o.r(CITIES + 92 * CITY_SLOT + 6, "<I"),
    }


def joined(values):
    return "+".join(str(v) for v in values) or "-"


def encode(case, result):
    techs = "".join("1" if (c, t) in case["techs"] else "0"
                    for c in (case["civ"], case["owner"]) for t in (0x49, 0x3A))
    units = joined(f"{t}:{m}" for t, m in case["units"])
    calls = joined(result["calls"]).replace(" ", "_")
    return (
        f"{case['civ']} {case['owner']} {case['human']} {case['active']} {case['battle']} "
        f"{case['type']} {case['treaty']:x} {case['back']:x} {int(case['marco'])} {techs} "
        f"{case['manhattan']} {case['size']} {case['flags']:x} {int(case['palace'])} "
        f"{case['barb_option']} {units} {case['difficulty']} {case['owner_word']} "
        f"{case['owner_gov']} {case['spent']} {joined(case['draws'])} {case['pick']} -> "
        f"{joined(result['items'])} {joined(result['greyed'])} "
        f"{joined(result['dispatched'])} {result['draws']} {result['treaty']:x} "
        f"{result['back']:x} {result['spent']} {result['flags']:x} {calls}"
    )


HEADER = (
    "# civ owner human_mask active battle type treaty(civ->owner,hex) back(owner->civ,hex) "
    "marco techs(civ 0x49,civ 0x3a,owner 0x49,owner 0x3a) manhattan size city_flags(hex) "
    "palace barb_option units(type:minus18) difficulty owner_word(+0x1c) owner_gov(+0x15) "
    "spent draws pick -> items greyed dispatched draws_used treaty(hex) back(hex) spent "
    "city_flags(hex) calls"
)


def run(binary, count, seed=566):
    o = Original(binary)
    rng = random.Random(seed)
    lines = [HEADER]
    summary = {"cases": count, "human_menu": 0, "embassy": 0, "investigate": 0,
               "redirected": 0, "other_missions": 0, "computer": 0}
    for _ in range(count):
        case = random_case(rng)
        result = run_case(o, case)
        if result["items"]:
            summary["human_menu"] += 1
        else:
            summary["computer"] += 1
        d = result["dispatched"]
        if d[:2] == [0, 1]:
            summary["redirected"] += 1
        if d and d[-1] == 0:
            summary["embassy"] += 1
        elif d and d[-1] == 1:
            summary["investigate"] += 1
        elif d:
            summary["other_missions"] += 1
        lines.append(encode(case, result))
    return lines, summary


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
    lines, summary = run(binary, a.count)
    text = "\n".join(lines) + "\n"
    report = {
        "source": "civ2.bak",
        "source_sha256": hashlib.sha256(binary).hexdigest(),
        "routine": "0x4a53ab (Diplomat/Spy mission at a foreign city)",
        "call_site": "0x54d0ef in the move routine 0x54c69b",
        "executed_unchanged": ["0x4545d2", "0x43002e", "0x4a46c6 (Diplomat branch)"],
        "replaced": {
            "0x557b4b/0x40cf20/0x5590e8/0x5590c4/0x559254/0x558d3b/0x409580/0x55822a":
                "menu dialog object (items and greyed items recorded, pick answered)",
            "0x444a61/0x444a28/0x49c820": "wonder and advance tests answered from the case",
            "0x5b11d0": "CRT rand() answered from the case's draws",
            "0x426f3e/0x4eabed/0x40cf90/0x4f0910": "embassy report, city window, message box "
                                                    "(key recorded), network message",
            "0x56a8c2/0x56c652": "unit deletion (recorded)",
            "other": "text, picture and sound helpers (UI)",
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
