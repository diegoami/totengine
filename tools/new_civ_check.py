#!/usr/bin/env python3
"""Original new-civ initializer 0x488499(civ), slice A (#566): from its first instruction to the
start-position search at 0x489235, executed from the unpatched civ2.bak under Unicorn.

Slice A resets the civ's record (gold, rates, government, counters, treaty words, stamps), sets its
attitudes of and by the other civs (`rand() % 80`), clears its per-type arrays, after turn 0 grants
it technologies, and for a computer civ picks its leader from the 21-leader table. The barbarians
(civ 0) return from the routine inside this part. The result is the memory diff of the civ tables,
the leader table and the mask bytes, plus the recorded calls.

Run unchanged: the routine itself, the clamp 0x566a30, the popcount 0x566a96 and the small table
helpers 0x479d36/0x479e8d/0x479240. Replaced callees (recorded or answered from the case): the AI note 0x4796d0 (`notes`; not ported), the
network wait 0x45711a and its text/box helpers, the CRT rand() 0x5b11d0 (the case's draws), the
technology filter 0x4a2098 (the case's answer per advance) and the grant 0x49dedf (`grant:` with its
arguments). The start-position search, the starting units and the map refresh (0x489235 on) are not
run: the probe stops there. The vectors hold synthetic numbers only.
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

ROUTINE, STOP = 0x488499, 0x489235
HUMAN, ALIVE, NET, TURN, DIFFICULTY = 0x60765B, 0x60765A, 0x607652, 0x607648, 0x607658
LEADERS, LEADER_STRIDE, LEADER_COUNT = 0x606F4B, 60, 21
PRESET, DISCOVERER, KNOWERS = 0x5D5718, 0x60766E, 0x6076D2
GAME_MODE, MAP_BOX = 0x607782, 0x6705AE
REGIONS = ((0x5F5A00, 0x5FD150), (0x606F40, 0x607440), (0x607640, 0x607740), (0x5D5700, 0x5D5740),
           (0x65BE40, 0x65BE60), (0x666500, 0x666510), (0x5D156C, 0x5D1570))
STRIDE = sc.CIV_STRIDE
FILL_SEED = 0x488499


class Original(sc.Original):
    FIRST_STOP = 3
    STOP_AT_SEARCH = True  # slice A ends at 0x489235; slice B's probe runs on

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        if self.STOP_AT_SEARCH:
            self.cpu.hook_add(UC_HOOK_CODE, self._stop(STOP), begin=STOP, end=STOP)
        for address, pop in ((0x468ADE, 8),):
            self.cpu.hook_add(UC_HOOK_CODE, self._stub(address, pop), begin=address, end=address)
        for address in (0x58FA3B, 0x40893E, 0x4A2098, 0x4796D0):
            self.cpu.hook_add(UC_HOOK_CODE, self._stub(address, 0), begin=address, end=address)
        from unicorn import UC_HOOK_MEM_WRITE
        self.writes = []
        for lo, hi in REGIONS:
            self.cpu.hook_add(UC_HOOK_MEM_WRITE, self._write, begin=lo, end=hi - 1)

    def _write(self, _cpu, _access, address, size, value, _user):
        self.writes.append((address, size, value & ((1 << (8 * size)) - 1)))

    def _stub(self, address, pop):
        base = super()._stub(address, pop)
        if address == 0x4796D0:
            def note(cpu, a, size, user):
                args = struct.unpack("<6i", cpu.mem_read(cpu.reg_read(self.sp) + 4, 24))
                self.notes.append(args)
                base(cpu, a, size, user)
            return note
        if address != 0x4A2098:
            return base

        def hook(cpu, a, size, user):
            args = struct.unpack("<3i", cpu.mem_read(cpu.reg_read(self.sp) + 4, 12))
            base(cpu, a, size, user)
            cpu.reg_write(self.ax, self.case["filter"][args[1] % 100])
        return hook


def snapshot(o):
    return {lo: bytes(o.cpu.mem_read(lo, hi - lo)) for lo, hi in REGIONS}


class Lcg:
    """The case generator both this probe and the Rust replay use (seed -> the whole case)."""

    def __init__(self, seed):
        self.x = seed & 0xFFFFFFFF

    def next(self):
        self.x = (self.x * 1664525 + 1013904223) & 0xFFFFFFFF
        return self.x >> 16

    def below(self, n):
        return self.next() % n


def random_case(seed):
    g = Lcg(seed)
    civ = (0, 1, 2, 3, 4, 5, 6, 7, 1, 2, 3)[g.below(11)]
    k = g.below(5)
    human = (0, 0x02, 0x0A, 0xFF, g.below(256))[k]
    alive = g.below(256)
    if g.below(4):
        alive |= 1 << civ
    turn = (0, 0, 1, 5, 15, 120, 300)[g.below(7)]
    difficulty, net, mode = g.below(6), g.below(3), g.below(3)
    box = (0, 1, 2, 4)[g.below(4)]
    leaders = []
    sparse = g.below(20) == 0  # a civ without any leader of its own
    for _ in range(LEADER_COUNT):
        near, other = g.below(100), g.below(8)
        if sparse:
            other = (civ + 1 + other % 7) % 8
        leaders.append({"owner": civ if near < 20 and not sparse else other, "used": (0, 0, 0, 1, 2, 5)[g.below(6)],
                        "alt": g.below(2), "flag2": g.below(256), "name": g.below(30000),
                        "names": [g.below(30000), g.below(30000)]})
    preset = []
    for _ in range(8):
        pick, value = g.below(4), g.below(LEADER_COUNT)
        preset.append(255 if pick < 3 else value)
    return {"seed": seed, "civ": civ, "human": human, "alive": alive, "turn": turn,
            "difficulty": difficulty, "net": net, "mode": mode, "box": box, "leaders": leaders,
            "preset": preset, "discoverer": [g.below(8) for _ in range(100)],
            "knowers": [g.below(256) for _ in range(100)],
            "filter": [g.below(2) for _ in range(100)],
            "draws": [1 + g.below(32767) for _ in range(400)],
            "flags": g.below(65536), "name_byte": g.below(256),
            "slots": [g.below(256) - 128 for _ in range(48)],
            "notes": [[g.below(40), g.below(40), (-1, 0, 1, 5, -1)[g.below(5)], g.below(10)]
                      for _ in range(16)]}


def setup(o, case):
    o.reset()
    for lo, hi in REGIONS:
        o.cpu.mem_write(lo, bytes(hi - lo))
    o.w(HUMAN, case["human"], "<B")
    o.w(ALIVE, case["alive"], "<B")
    o.w(NET, case["net"], "<B")
    o.w(TURN, case["turn"], "<h")
    o.w(DIFFICULTY, case["difficulty"], "<B")
    o.w(GAME_MODE, case["mode"], "<B")
    o.w(MAP_BOX, case["box"], "<h")
    for i, leader in enumerate(case["leaders"]):
        base = LEADERS + LEADER_STRIDE * i
        o.w(base, leader["used"], "<B")
        o.w(base + 1, leader["alt"], "<B")
        o.w(base + 2, leader["flag2"], "<B")
        o.w(base + 3, leader["owner"], "<h")
        o.w(base + 7, leader["name"], "<h")
        for k, name in enumerate(leader["names"]):
            o.w(base + 13 + 2 * k, name, "<h")
    for civ, value in enumerate(case["preset"]):
        o.w(PRESET + civ, value, "<B")
    base = case["civ"] * STRIDE
    o.w(0x5F68A0 + base, case["flags"], "<H")
    o.w(0x5F7390 + base, case["name_byte"], "<B")
    for k, v in enumerate(case["slots"]):
        o.w(0x5F73B9 + base + 8 * k, v, "<b")
    for k, (x, y, t, f) in enumerate(case["notes"]):
        o.w(0x5F7532 + base + 8 * k, x, "<h")
        o.w(0x5F7534 + base + 8 * k, y, "<h")
        o.w(0x5F7538 + base + 8 * k, t, "<b")
        o.w(0x5F7539 + base + 8 * k, f, "<b")
    for i in range(100):
        o.w(DISCOVERER + i, case["discoverer"][i], "<B")
        o.w(KNOWERS + i, case["knowers"][i], "<B")


def diff(before, after):
    runs = []
    for lo, hi in REGIONS:
        a, b = before[lo], after[lo]
        i = 0
        while i < len(a):
            if a[i] != b[i]:
                j = i
                while j < len(a) and a[j] != b[j]:
                    j += 1
                runs.append((lo + i, bytes(b[i:j])))
                i = j
            else:
                i += 1
    return runs


def written(log):
    """The final value of every byte the routine wrote, as sorted (address, byte) runs."""
    final = {}
    for address, size, value in log:
        for k in range(size):
            final[address + k] = (value >> (8 * k)) & 0xFF
    runs, cur = [], None
    for address in sorted(final):
        if cur and address == cur[0] + len(cur[1]):
            cur[1].append(final[address])
        else:
            cur = [address, bytearray([final[address]])]
            runs.append(cur)
    return [(a, bytes(b)) for a, b in runs]


def run_case(o, case):
    setup(o, case)
    o.case = case
    o.writes, o.notes = [], []
    o.call(ROUTINE, case["civ"])
    return {"stopped": o.stopped, "calls": list(o.calls), "draws": o.draws_used, "notes": list(o.notes),
            "result": struct.unpack("<i", struct.pack("<I", o.cpu.reg_read(o.ax)))[0],
            "diff": written(o.writes)}


def rle(data):
    """Hex with runs of four or more equal bytes written NxHH, tokens joined by dots."""
    tokens, i = [], 0
    while i < len(data):
        j = i
        while j < len(data) and data[j] == data[i]:
            j += 1
        if j - i >= 4:
            tokens.append(f"{j - i}x{data[i]:02x}")
            i = j
        else:
            k = i
            while k < len(data) and (k + 3 >= len(data) or len(set(data[k:k + 4])) > 1):
                k += 1
            k = max(k, i + 1)
            tokens.append(data[i:k].hex())
            i = k
    return ".".join(tokens)


def encode(case, r):
    out = ",".join(f"{a:x}:{rle(b)}" for a, b in r["diff"])
    stopped = "stop" if r["stopped"] == STOP else "return"
    grants = [c.split(":") for c in r["calls"] if c.startswith("grant:")]
    assert len(grants) == len(r["calls"]) and all(g[1] == g[3] == str(case["civ"]) for g in grants)
    calls = ",".join(g[2] for g in grants) or "-"
    notes = ",".join(f"{n[1]}:{n[2]}:{n[3]}:{n[4]}" for n in r["notes"]) or "-"
    assert all(n[0] == case["civ"] and n[5] == 0 for n in r["notes"])
    return (f"{case['seed']} {case['civ']} {case['turn']} {stopped} {r['result']} {r['draws']} "
            f"{calls} {notes} {out}")


HEADER = ("# seed civ turn -> stop|return result draws_used granted-advances(the 0x49dedf calls, civ, advance, civ, 0, 0) notes(the 0x4796d0 calls: x:y:byte:byte) written(addr:bytes runs, final values; "
          "NxHH = N equal bytes). The whole case derives from the seed (Lcg in tools/new_civ_check.py).\n")


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--home", default=os.environ.get("CIVTOT_HOME"))
    p.add_argument("--count", type=int, default=1200)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    if not a.home:
        p.error("set CIVTOT_HOME or pass --home")
    binary = (Path(a.home) / "civ2.bak").read_bytes()
    o = Original(binary)
    lines, stops = [], 0
    for n in range(a.count):
        case = random_case(0x488499 + 7919 * n)
        r = run_case(o, case)
        stops += r["stopped"] == STOP
        lines.append(encode(case, r))
    text = HEADER + "\n".join(lines) + "\n"
    report = {"source": "civ2.bak", "source_sha256": hashlib.sha256(binary).hexdigest(),
              "routine": "0x488499 (new-civ initializer) from its first instruction to 0x489235",
              "cases": a.count, "stopped_at_start_search": stops,
              "declaration": " ".join(__doc__.split()),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "declaration"}))


if __name__ == "__main__":
    main()
