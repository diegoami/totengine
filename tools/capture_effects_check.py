#!/usr/bin/env python3
"""Original capture dispatcher 0x53c765(city, captor, mode), its second part (#566): from 0x53d2ee to
0x53dee9, executed from the unpatched civ2.bak under Unicorn.

The first part (`tools/capital_check.py`) ends at 0x53d2ee; everything this part reads from the first part
lives in the routine's frame: the arguments (city, captor, mode) and five locals (the victim `[ebp-0x80]`,
the recapture flag `[ebp-0x78]` (the captor is the city's original owner), the loot `[ebp-0x70]` and the city's column and row `[ebp-0x720]` and
`[ebp-0x72c]`). The probe **enters at 0x53d2ee with a fabricated frame** holding those, which is exact
because no other local is read before it is written (checked from the disassembly).

The part runs natively: the loss of a wonder in production (a notice only), the city's wonders (the
notices, and wonder 20's `0x4c6121`), the loot (`0x566a30` clamps it to the victim's treasury; the victim
pays, a non-barbarian captor receives), the city's reset (word `+0x1e`, flag bits, the production's unit
count), the loss of improvements 1, 4, 11 and 7 (`0x4300af`) without a recapture, the random loss of half
the improvement bits, the loss of a size point (`size > 1`, else a chain of conditions on who is human,
the ranks and a `rand()`), the destruction of a size-0 city, and, for a surviving city, the captor's
record word `0x5f68b6`, the 21-tile sweep, the new owner and the final claims. Replaced callees (recorded):
the text, picture and dialog calls (`ui:ADDR`), the network messages (`net:`, `msg:`), the map helpers
`0x5716d5` (`see:`), `0x5711c9` (`reveal:`), `0x57145c` (`claim:`), `0x57027a` (`tile:`), the knowledge
mark `0x42fa90` (`known:`), the AI hooks `0x4792e5` (`ai:`) and `0x4d399d` (`aihook:`), the city
destruction `0x43456d` (`destroy:`), the wonder test `0x444a28` (the case) and `rand()` `0x5b11d0` (the
case's generator). Run unchanged: `0x566a30`, `0x4300af`, `0x5701d1`, `0x566ae2`, `0x4030f0`, `0x56fff0`.
The sweep's offset tables `0x5d1620`/`0x5d1650` are overwritten with synthetic offsets (inputs, as in
the new-civ initializer). The vectors hold synthetic numbers only.
"""

import argparse
import hashlib
import json
import os
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import steal_tech_check as sc  # noqa: E402

ENTRY, STOP = 0x53D2EE, 0x53DEE9
CIV, CITIES, CITY = sc.CIV_STRIDE, sc.CITIES, 92
CITY_COUNT = sc.CITY_COUNT
FRAME = 0x10F000
BUFFER = 0x740000
ACTIVE_PTR = 0x5DEAA8
ALIVE, HUMANS, NET, TURN, CURRENT = 0x60765A, 0x60765B, 0x607652, 0x607648, 0x67A6E0
BATTLE, RANKS, FIRST_HUMAN, HOOK_FLAG = 0x6031B8, 0x607772, 0x607771, 0x5D0A0C
OFFSET_X, OFFSET_Y = 0x5D1620, 0x5D1650
REGIONS = ((0x5F5A00, 0x5FD150), (CITIES, CITIES + CITY * 16))
UI = (0x47A074, 0x40CEF0, 0x41F4B8, 0x41B080, 0x4094D0, 0x4094F0, 0x40CEC0, 0x409520, 0x40CDF0,
      0x42F8D0, 0x5590E8, 0x5590C4, 0x409580, 0x467D19, 0x40D7E7, 0x4C558F, 0x532E2A)
NET_CALL, MSG, WONDER20, AI, SEE, REVEAL, CLAIM, TILE, KNOWN, DESTROY, AIHOOK, NOTE = (
    0x4F0910, 0x45711A, 0x4C6121, 0x4792E5, 0x5716D5, 0x5711C9, 0x57145C, 0x57027A, 0x42FA90,
    0x43456D, 0x4D399D, 0x45A4B0)
OTHER = (0x490851, 0x5B0A5C, 0x571972, 0x5719C8, 0x444A28, 0x5B11D0, 0x40CFC0, 0x444A61)
THISCALL = {**sc.THISCALL, 0x42F8D0: 4, AIHOOK: 16}
EXTRA = set(UI) | {NET_CALL, MSG, WONDER20, AI, SEE, REVEAL, CLAIM, TILE, KNOWN, DESTROY, NOTE, AIHOOK} | set(OTHER)


class Lcg:
    """The case generator both this probe and the Rust replay use (seed -> the whole case)."""

    def __init__(self, seed):
        self.x = seed & 0xFFFFFFFF

    def next(self):
        self.x = (self.x * 1664525 + 1013904223) & 0xFFFFFFFF
        return self.x >> 16

    def below(self, n):
        return self.next() % n


SIZES = (0, 1, 1, 2, 3, 5, 127, 200)
PRODS = (-0x30, -0x28, -0x28, -0x10, 0, 1, 5, 0x30)


def random_case(seed):
    g = Lcg(seed)
    width = 2 * (3 + g.below(3))
    height = 4 + g.below(3)
    flat = g.below(4) == 0
    victim = 1 + g.below(7)
    captor = g.below(8)
    if captor == victim:
        captor = (captor + 1) % 8
    mode = g.below(3)
    recapture = g.below(4) == 0
    loot = (0, 1, 50, 200, 999, 5000)[g.below(6)]
    alive = g.below(256)
    kind = g.below(4)
    humans = (1 << g.below(8)) if kind == 0 else (2 if kind == 1 else g.below(256))
    ranks = [g.below(8) for _ in range(8)]
    first_human = g.below(8)
    current = g.below(8)
    net = (0, 0, 3, 4)[g.below(4)]
    battle = g.below(8) == 0
    hook = g.below(2)
    turn = g.below(300)
    gold = [g.below(3000) for _ in range(8)]
    word_68b6 = g.below(65536)
    ncity = 2 + g.below(7)
    cities = []
    for _ in range(ncity):
        x = g.below(width)
        y = g.below(height)
        cmap = 1 if g.below(8) == 0 else 0
        owner = victim if g.below(10) < 7 else g.below(8)
        size = SIZES[g.below(8)]
        prod = PRODS[g.below(8)]
        flags = g.below(256) | (g.below(256) << 8)
        word_1e = g.below(65536)
        impr = [g.below(256) for _ in range(5)]
        vis = g.below(256)
        live = g.below(8) != 0
        cities.append({"x": x, "y": y, "map": cmap, "owner": owner, "size": size, "prod": prod,
                       "flags": flags, "w1e": word_1e, "impr": impr, "vis": vis, "live": live})
    target = g.below(ncity)
    cities[target].update(owner=victim, live=True, map=0)
    if g.below(2):
        cities[target]["prod"] = (-0x30, -0x28, 3, 7)[g.below(4)]
    # Several of the other cities build the same wonder as the target.
    for k in range(ncity):
        if k != target and g.below(2):
            cities[k]["prod"] = cities[target]["prod"]
    ptypes = [[g.below(4) for _ in range(80)] for _ in range(8)]
    present = [[g.below(2) for _ in range(4)] for _ in range(8)]
    wonders = [target if g.below(6) == 0 else -1 for _ in range(28)]
    offsets = [(g.below(5) - 2, g.below(5) - 2) for _ in range(21)]
    count = (width // 2) * height + width // 2 + 2
    records = [[g.below(256), g.below(256), g.below(256), g.below(4), g.below(256), g.below(256)]
               for _ in range(count)]
    return {"seed": seed, "w": width, "h": height, "flat": flat, "victim": victim, "captor": captor,
            "mode": mode, "recapture": recapture, "loot": loot, "alive": alive, "humans": humans, "ranks": ranks,
            "first_human": first_human, "current": current, "net": net, "battle": battle,
            "hook": hook, "turn": turn, "gold": gold, "w68b6": word_68b6, "cities": cities,
            "target": target, "ptypes": ptypes, "present": present, "wonders": wonders,
            "offsets": offsets, "records": records, "rng": g}


class Original(sc.Original):
    FIRST_STOP = 3
    THISCALL = THISCALL
    ENTRY, STOP = ENTRY, STOP

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE, UC_HOOK_MEM_WRITE
        for address in EXTRA:
            if address not in sc.CDECL and address not in THISCALL:
                self.cpu.hook_add(UC_HOOK_CODE, self._stub(address, 0), begin=address, end=address)
        for stop in (self.STOP, *getattr(self, "ALT_STOPS", ())):
            self.cpu.hook_add(UC_HOOK_CODE, self._halt, begin=stop, end=stop)
        self.writes = []
        for lo, hi in REGIONS:
            self.cpu.hook_add(UC_HOOK_MEM_WRITE, self._write, begin=lo, end=hi - 1)

    def _write(self, _cpu, _access, address, size, value, _user):
        self.writes.append((address, size, value & ((1 << (8 * size)) - 1)))

    def _halt(self, cpu, address, _size, _):
        self.stopped = address
        cpu.emu_stop()

    def _stub(self, address, pop):
        if address not in EXTRA:
            return super()._stub(address, pop)

        def hook(cpu, _address, _size, _):
            esp = cpu.reg_read(self.sp)
            a = struct.unpack("<10i", cpu.mem_read(esp + 4, 40))
            c = self.case
            result = 0
            calls = self.calls
            if address == 0x47A074:
                calls.append("ui:47a074")
                result = 0x7000 + a[0]
            elif address in UI:
                calls.append(f"ui:{address:x}")
            elif address == NET_CALL:
                calls.append(f"net:{a[0]:x}:{a[2]}:{a[3]}:{a[4]}:{a[5]}")
            elif address == MSG:
                calls.append(f"msg:{a[0]:x}:{a[2]}:{a[3]}:{a[4]}")
            elif address == WONDER20:
                calls.append(f"wonder20:{a[0]}")
            elif address == AI:
                calls.append(f"ai:{a[0]}:{a[1]}:{a[2]}:{a[3]}:{a[4]}")
            elif address == SEE:
                calls.append(f"see:{a[0]}:{a[1]}:{a[2]}:{a[3]}:{a[4]}")
            elif address == REVEAL:
                calls.append(f"reveal:{a[0]}:{a[1]}:{a[2]}:{a[3]}:{a[4]}:{a[5]}")
            elif address == CLAIM:
                calls.append(f"claim:{a[0]}:{a[1]}:{a[2]}:{a[3]}:{a[4]}")
            elif address == TILE:
                calls.append(f"tile:{a[0]}:{a[1]}:{a[2]}:{a[3]}")
            elif address == KNOWN:
                calls.append(f"known:{a[0]}:{a[1]}")
            elif address == DESTROY:
                calls.append(f"destroy:{a[0]}:{a[1]}")
            elif address == AIHOOK:
                calls.append(f"aihook:{a[0]}:{a[1]}:{a[2]}:{a[3]}")
            elif address == NOTE:
                calls.append(f"note:{a[0]}")
            elif address == 0x490851:
                calls.append(f"net490851:{a[0]:x}")
            elif address == 0x5B0A5C:
                calls.append(f"sleep:{a[0]:x}")
            elif address == 0x571972:
                calls.append("sweep-start")
            elif address == 0x5719C8:
                calls.append("sweep-end")
            elif address == 0x444A28:
                result = c["wonders"][a[0]] if 0 <= a[0] < 28 else -1
            elif address == 0x5B11D0:
                result = c["rng"].below(32768)
                calls.append("rand")
            elif address == 0x444A61:
                result = c["wonder_tests"][a[1]][a[0]] if "wonder_tests" in c else 0
            elif address == 0x40CFC0:
                calls.append("ui:40cfc0")
                result = 0x7000 + a[0]
            ret = struct.unpack("<I", cpu.mem_read(esp, 4))[0]
            cpu.reg_write(self.ax, result & 0xFFFFFFFF)
            cpu.reg_write(self.sp, esp + 4 + pop)
            cpu.reg_write(self.ip, ret)
        return hook

    def setup(self, c):
        self.reset()
        self.w(NET, c["net"], "<B")
        self.w(sc.CUR_MAP, 0, "<i")
        self.w(sc.MAP_W, c["w"], "<h")
        self.w(0x6705A2, c["h"], "<h")
        self.w(sc.GAME_FLAGS, 0x8000 if c["flat"] else 0, "<H")
        self.w(TURN, c["turn"], "<h")
        self.w(ALIVE, c["alive"], "<B")
        self.w(HUMANS, c["humans"], "<B")
        self.w(CURRENT, c["current"], "<i")
        self.w(BATTLE, int(c["battle"]), "<h")
        self.w(FIRST_HUMAN, c["first_human"], "<B")
        self.w(HOOK_FLAG, c["hook"], "<i")
        for civ in range(8):
            self.w(RANKS + civ, c["ranks"][civ], "<B")
            base = civ * CIV
            self.w(0x5F68AA + base, c["gold"][civ], "<i")
            self.w(0x5F68B6 + base, c["w68b6"], "<H")
            self.cpu.mem_write(0x5F6A20 + base, bytes(c["ptypes"][civ]))
            self.cpu.mem_write(0x5F6E70 + base, bytes(c["present"][civ]))
        for i, (dx, dy) in enumerate(c["offsets"]):
            self.w(OFFSET_X + i, dx, "<b")
            self.w(OFFSET_Y + i, dy, "<b")
        self.cpu.mem_write(CITIES, bytes(CITY * 16))
        for slot, k in enumerate(c["cities"]):
            rec = bytearray(CITY)
            struct.pack_into("<hhh", rec, 0, k["x"], k["y"], k["map"])
            struct.pack_into("<I", rec, 6, k["flags"])
            rec[0x0A], rec[0x0B] = k["owner"], k["size"]
            rec[0x0E] = k["vis"]
            struct.pack_into("<H", rec, 0x1E, k["w1e"])
            rec[0x36:0x3B] = bytes(k["impr"])
            rec[0x3B] = k["prod"] & 0xFF
            struct.pack_into("<I", rec, 0x56, 1000 + slot if k["live"] else 0)
            self.cpu.mem_write(CITIES + CITY * slot, bytes(rec))
        self.w(CITY_COUNT, len(c["cities"]), "<h")
        self.w(ACTIVE_PTR, BUFFER, "<I")
        self.cpu.mem_write(BUFFER, b"".join(bytes(r) for r in c["records"]))

    def run_case(self, c):
        self.setup(c)
        self.writes = []
        self.case = c
        self.calls = []
        self.stopped = None
        t = c["cities"][c["target"]]
        frame = {0x08: c["target"], 0x0C: c["captor"], 0x10: c["mode"]}
        locals_ = {-0x80: c["victim"], -0x78: int(c["recapture"]), -0x70: c["loot"], -0x720: t["x"],
                   -0x72C: t["y"]}
        self.cpu.mem_write(FRAME, struct.pack("<I", sc.SENTINEL))
        for off, v in {**frame, **locals_}.items():
            self.cpu.mem_write(FRAME + off, struct.pack("<i", v))
        self.cpu.reg_write(self.bp, FRAME)
        self.cpu.reg_write(self.sp, FRAME - 0x780)
        self.cpu.emu_start(self.ENTRY, sc.SENTINEL, count=3_000_000)
        assert self.stopped == self.STOP, f"seed {c['seed']} stopped at {self.cpu.reg_read(self.ip):#x}"
        final = {}
        for address, size, value in self.writes:
            for k in range(size):
                final[address + k] = (value >> (8 * k)) & 0xFF
        return final, list(self.calls)


def encode(c, out):
    writes, calls = out
    w = ",".join(f"{a:x}={v:x}" for a, v in sorted(writes.items())) or "-"
    return f"{c['seed']} -> {w} {','.join(calls) or '-'}"


HEADER = ("# seed -> writes(addr=byte, final values) calls. The seed draws the whole case (Lcg of "
          "tools/capture_effects_check.py, replayed by engine::capture_effects); entry at 0x53d2ee with a fabricated "
          "frame, stop at 0x53dee9\n")


def run(binary, count, seed0=91000):
    o = Original(binary)
    cases = [random_case(seed0 + 17 * i) for i in range(count)]
    outs = [o.run_case(c) for c in cases]
    return cases, [encode(c, out) for c, out in zip(cases, outs)], outs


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
    cases, lines, outs = run(binary, a.count)
    text = HEADER + "\n".join(lines) + "\n"
    kinds = {"destroyed": 0, "transferred": 0, "size_lost": 0, "wonder_in_production": 0,
             "city_wonder": 0, "wonder20": 0, "improvements_lost": 0, "loot_paid": 0,
             "barbarian_captor": 0, "chain_rand": 0}
    for c, (writes, calls) in zip(cases, outs):
        at = CITIES + CITY * c["target"]
        kinds["destroyed"] += any(x.startswith("destroy:") for x in calls)
        kinds["transferred"] += any(x.startswith("known:") for x in calls)
        kinds["size_lost"] += (at + 0xB) in writes
        kinds["wonder_in_production"] += "ui:41b080" in calls
        kinds["city_wonder"] += any(x.startswith("ui:409520") or x == "ui:4094d0" for x in calls)
        kinds["wonder20"] += "wonder20:%d" % c["captor"] in calls
        kinds["improvements_lost"] += (at + 0x36) in writes
        kinds["loot_paid"] += (0x5F68AA + c["captor"] * CIV) in writes
        kinds["barbarian_captor"] += c["captor"] == 0
        kinds["chain_rand"] += calls.count("rand") > 0 and c["cities"][c["target"]]["size"] <= 1
    report = {"source": "civ2.bak", "source_sha256": hashlib.sha256(binary).hexdigest(),
              "routine": "0x53c765 second part, 0x53d2ee to 0x53dee9", "cases": a.count,
              "outcomes": kinds, "declaration": " ".join(__doc__.split()),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "declaration"}))


if __name__ == "__main__":
    main()
