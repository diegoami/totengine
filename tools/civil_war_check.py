#!/usr/bin/env python3
"""Original civil war 0x53b99f(victim) (#566), executed whole from the unpatched civ2.bak under
Unicorn: a civ that loses its Palace splits in two.

The routine asks its gate `0x4d38ef`, takes the highest free civ slot (both the civ's unit word
`0x5f690e` and city word `0x5f6910` zero), tallies the victim's city sizes per landmass and finds its
Palace city, creates the new civ (`0x488499` with the alive bit cleared), halves the gold and the
word `0x5f6916` into it, copies the government, the rates and 13 record bytes, sets the treaty words
and the turn stamps, shows the new civ every tile the victim sees, hands over cities (by landmass,
else the cities farthest from the capital until three times their size reaches the victim's population
word), changes the owner of the victim's units that stand on or belong to a city of the war, and puts
a Palace back in the most central city of each civ (`0x53b6ba`, `0x4300af`).

Run unchanged: the routine, the central-city search `0x53b6ba`, the city transfer `0x53b87a`, the
stack walks `0x56909a`/`0x568fdf`, the city-at-tile search `0x42fe9b`, the tile accessors, the
landmass reader `0x5701d1` and the improvement test `0x43002e` (real tile buffers and records).
Replaced (recorded; the vectors hold addresses, never the game's text): the gate `0x4d38ef`
(`gate:victim`, answered), the civ creation `0x488499` (`newciv:civ`, answered; its effects are
slice A of `engine::new_civ`), the text and box calls (`text:slot:civ`, `box:addr`), the knowledge mark
`0x42fa90` (`known:city:civ`), the tile claim `0x57145c` (`claim:x:y:civ:1:map`), the tile sweep
`0x571972`/`0x5711c9`/`0x5719c8`, the Palace placement `0x4300af` (`palace:city`) and the redraw
`0x467e21` (`refresh:civ:1`). The network branches (`[0x607652] >= 3`) are not run. Every case is a
seed (`Lcg`); the Rust replay draws the same numbers in the same order. The vectors hold every byte
the routine writes (final values) and synthetic numbers only.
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

ROUTINE = 0x53B99F
STRIDE = sc.CIV_STRIDE
CITIES, CITY_COUNT, CITY_STRIDE = sc.CITIES, sc.CITY_COUNT, 92
UNITS, UNIT_STRIDE, UNIT_COUNT = 0x607C58, 40, 0x607666
BUFFER, BUFFER_STEP = 0x740000, 0x10000
ACTIVE_PTR, MAP_PTRS = 0x5DEAA8, 0x6762E8
ALIVE, NET, TURN, CURRENT = 0x60765A, 0x607652, 0x607648, 0x67A6E0
REGIONS = ((0x5F5A00, 0x5FD150), (0x5FD150, 0x5FD150 + CITY_STRIDE * 16),
           (UNITS, UNITS + UNIT_STRIDE * 16), (ALIVE, ALIVE + 1))
GATE, NEWCIV, NAME, TEXT, BOX = 0x4D38EF, 0x488499, 0x40CFC0, 0x40CEF0, 0x41B190
KNOWN, CLAIM, BEGIN, END, REVEAL, PALACE, REFRESH = (0x42FA90, 0x57145C, 0x571972, 0x5719C8,
                                                       0x5711C9, 0x4300AF, 0x467E21)
# Branch markers for the report only (never part of the vectors): first instruction of each path.
MARKERS = {0x53C152: 'landmass', 0x53C223: 'distance', 0x53BC76: 'created', 0x53C463: 'unit'}
STUBS = (GATE, NEWCIV, NAME, TEXT, BOX, KNOWN, CLAIM, BEGIN, END, REVEAL, PALACE, REFRESH)


class Lcg:
    """The case generator both this probe and the Rust replay use (seed -> the whole case)."""

    def __init__(self, seed):
        self.x = seed & 0xFFFFFFFF

    def next(self):
        self.x = (self.x * 1664525 + 1013904223) & 0xFFFFFFFF
        return self.x >> 16

    def below(self, n):
        return self.next() % n


FLAGS = (0x00, 0x01, 0x02, 0x03, 0x42, 0xC2, 0x82)


def tile_record(g):
    flags = FLAGS[g.below(7)] if g.below(2) else g.below(256)
    return [g.below(256), flags, g.below(256), g.below(4), g.below(256), g.below(256)]


def random_case(seed):
    g = Lcg(seed)
    victim = 1 + g.below(7)
    width = 2 * (3 + g.below(3))
    height = 4 + g.below(3)
    turn = (0, 5, 60, 200)[g.below(4)]
    alive = g.below(256) | (1 << victim)
    current = g.below(8)
    gate = g.below(8) != 0
    newok = g.below(6) != 0
    w690e = [g.below(60) + 1 if g.below(5) else 0 for _ in range(8)]
    w6910 = [g.below(12) + 1 if g.below(3) else 0 for _ in range(8)]
    free = 1 + g.below(7)
    if g.below(10) != 0 and free != victim:
        w690e[free] = 0
        w6910[free] = 0
    w6910[victim] = max(w6910[victim], 1)
    pops = [g.below(90) for _ in range(8)]
    gold = g.below(6000) - 1000
    w6916 = g.below(65536)
    gov = g.below(256)
    rates = g.below(65536)
    b68b8 = g.below(256)
    block = [g.below(256) for _ in range(13)]
    capital_x = g.below(width)
    ncity = 1 + g.below(8)
    cities = []
    for _ in range(ncity):
        cx = g.below(width)
        cy = g.below(height)
        cmap = 1 if g.below(6) == 0 else 0
        owner = victim if g.below(10) < 6 else g.below(8)
        size = (1, 2, 3, 4, 5, 8, 12, 20, 127, 200)[g.below(10)]
        live = g.below(8) != 0
        palace = g.below(4) == 0
        cities.append({"x": cx, "y": cy, "map": cmap, "owner": owner, "size": size, "live": live,
                       "palace": palace})
    if g.below(10) != 0:
        k = g.below(ncity)
        cities[k].update(owner=victim, palace=True, map=0, live=True)
    pair = g.below(6) == 0
    if pair and ncity >= 2:
        # Two cities of the victim on one landmass whose signed sizes cancel (100 and -100).
        for k, size in ((0, 100), (1, 156)):
            cities[k].update(owner=victim, size=size, live=True, map=0)
    count = (width // 2) * height + width // 2 + 2
    records = [[tile_record(g) for _ in range(count)] for _ in range(2)]
    if pair and ncity >= 2:
        index = [(width // 2) * c["y"] + (c["x"] >> 1) for c in cities[:2]]
        records[0][index[0]][3] = records[0][index[1]][3] = 0
    for c in cities:
        index = (width // 2) * c["y"] + (c["x"] >> 1)
        rec = records[c["map"]][index]
        if g.below(4) != 0:
            rec[1] = (rec[1] & ~0xC2) | 0x02
        nibble = c["owner"] if g.below(4) != 0 else 0xF
        rec[5] = (rec[5] & 0x0F) | (nibble << 4)
    nunit = g.below(13)
    raw = []
    for _ in range(nunit):
        if g.below(2):
            kc = g.below(ncity)
            ux, uy, umap = cities[kc]["x"], cities[kc]["y"], cities[kc]["map"]
        else:
            ux = g.below(width)
            uy = g.below(height)
            umap = 1 if g.below(5) == 0 else 0
        uowner = victim if g.below(10) < 6 else g.below(8)
        home = -1 if g.below(4) < 2 else g.below(ncity)
        live = g.below(6) != 0
        raw.append({"x": ux, "y": uy, "map": umap, "owner": uowner, "home": home, "live": live})
    order = list(range(nunit))
    for k in range(nunit - 1, 0, -1):
        j = g.below(k + 1)
        order[k], order[j] = order[j], order[k]
    prev = [-1] * nunit
    nxt = [-1] * nunit
    last = {}
    for i in order:
        u = raw[i]
        if not u["live"]:
            continue
        key = (u["x"], u["y"], u["map"], u["owner"])
        if key in last:
            prev[i] = last[key]
            nxt[last[key]] = i
        last[key] = i
    for i, u in enumerate(raw):
        u["prev"], u["next"] = prev[i], nxt[i]
    return {"seed": seed, "victim": victim, "w": width, "h": height, "turn": turn, "alive": alive,
            "current": current, "gate": gate, "newok": newok, "w690e": w690e, "w6910": w6910,
            "pops": pops, "gold": gold, "w6916": w6916, "gov": gov, "rates": rates,
            "b68b8": b68b8, "block": block, "capital_x": capital_x, "cities": cities,
            "records": records, "units": raw}


class Original(sc.Original):
    FIRST_STOP = 3
    THISCALL = {**sc.THISCALL, GATE: 4}

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE, UC_HOOK_MEM_WRITE
        for address in STUBS:
            if address != GATE and address not in sc.CDECL:
                self.cpu.hook_add(UC_HOOK_CODE, self._stub(address, 0), begin=address, end=address)
        self.writes = []
        self.notes = set()
        for lo, hi in REGIONS:
            self.cpu.hook_add(UC_HOOK_MEM_WRITE, self._write, begin=lo, end=hi - 1)
        for address, note in MARKERS.items():
            self.cpu.hook_add(UC_HOOK_CODE, self._mark(note), begin=address, end=address)

    def _mark(self, note):
        return lambda *_: self.notes.add(note)

    def _write(self, _cpu, _access, address, size, value, _user):
        self.writes.append((address, size, value & ((1 << (8 * size)) - 1)))

    def _stub(self, address, pop):
        if address not in STUBS:
            return super()._stub(address, pop)

        def hook(cpu, _address, _size, _):
            esp = cpu.reg_read(self.sp)
            a = struct.unpack("<6i", cpu.mem_read(esp + 4, 24))
            c = self.case
            result = 0
            if address == GATE:
                self.calls.append(f"gate:{a[0]}")
                result = int(c["gate"])
            elif address == NEWCIV:
                self.calls.append(f"newciv:{a[0]}")
                result = int(c["newok"])
            elif address == NAME:
                self.calls.append(f"name:{a[0]}")
                result = 0x7000 + a[0]
            elif address == TEXT:
                self.calls.append(f"text:{a[0]}:{a[1] - 0x7000}")
            elif address == BOX:
                self.calls.append(f"box:{a[0]:x}")
            elif address == KNOWN:
                self.calls.append(f"known:{a[0]}:{a[1]}")
            elif address == CLAIM:
                self.calls.append(f"claim:{a[0]}:{a[1]}:{a[2]}:{a[3]}:{a[4]}")
            elif address == BEGIN:
                self.calls.append("sweep-start")
            elif address == END:
                self.calls.append("sweep-end")
            elif address == REVEAL:
                self.calls.append(f"reveal:{a[0]}:{a[1]}:{a[2]}:{a[3]}:{a[4]}:{a[5]}")
            elif address == PALACE:
                self.calls.append(f"palace:{a[0]}:{a[1]}:{a[2]}")
            elif address == REFRESH:
                self.calls.append(f"refresh:{a[0]}:{a[1]}")
            cpu.reg_write(self.ax, result & 0xFFFFFFFF)
            ret = struct.unpack("<I", cpu.mem_read(esp, 4))[0]
            cpu.reg_write(self.sp, esp + 4 + pop)
            cpu.reg_write(self.ip, ret)
        return hook

    def setup(self, c):
        self.reset()
        self.w(NET, 0, "<B")
        self.w(sc.CUR_MAP, 0, "<i")
        self.w(sc.MAP_W, c["w"], "<h")
        self.w(0x6705A2, c["h"], "<h")
        self.w(0x6705A4, (c["w"] // 2) * c["h"], "<h")
        self.w(sc.GAME_FLAGS, 0, "<H")
        self.w(TURN, c["turn"], "<h")
        self.w(ALIVE, c["alive"], "<B")
        self.w(CURRENT, c["current"], "<i")
        for civ in range(8):
            base = civ * STRIDE
            self.w(0x5F690E + base, c["w690e"][civ], "<h")
            self.w(0x5F6910 + base, c["w6910"][civ], "<h")
            self.w(0x5F6914 + base, c["pops"][civ], "<h")
        v = c["victim"] * STRIDE
        self.w(0x5F68AA + v, c["gold"], "<i")
        self.w(0x5F6916 + v, c["w6916"], "<H")
        self.w(0x5F68BD + v, c["gov"], "<B")
        self.w(0x5F68B0 + v, c["rates"], "<H")
        self.w(0x5F68B8 + v, c["b68b8"], "<B")
        for k, b in enumerate(c["block"]):
            self.w(0x5F6900 + v + k, b, "<B")
        self.w(0x5F68B4 + v, c["capital_x"], "<h")
        self.cpu.mem_write(CITIES, bytes(CITY_STRIDE * 16))
        for slot, city in enumerate(c["cities"]):
            rec = bytearray(CITY_STRIDE)
            struct.pack_into("<hhh", rec, 0, city["x"], city["y"], city["map"])
            rec[0x0A], rec[0x0B] = city["owner"], city["size"]
            rec[0x36] = 0x02 if city["palace"] else 0x00
            struct.pack_into("<I", rec, 0x56, 1000 + slot if city["live"] else 0)
            self.cpu.mem_write(CITIES + CITY_STRIDE * slot, bytes(rec))
        self.w(CITY_COUNT, len(c["cities"]), "<h")
        table = bytearray(UNIT_STRIDE * len(c["units"]))
        for i, u in enumerate(c["units"]):
            base = UNIT_STRIDE * i
            struct.pack_into("<HHH", table, base, u["x"], u["y"], u["map"])
            table[base + 9] = u["owner"]
            table[base + 0x12] = u["home"] & 0xFF
            struct.pack_into("<HH", table, base + 0x1A, u["prev"] & 0xFFFF, u["next"] & 0xFFFF)
            if u["live"]:
                struct.pack_into("<I", table, base + 0x1E, 1000 + i)
        self.cpu.mem_write(UNITS, bytes(table))
        self.w(UNIT_COUNT, len(c["units"]), "<h")
        self.w(ACTIVE_PTR, BUFFER, "<I")
        self.w(MAP_PTRS + 4, BUFFER + BUFFER_STEP, "<I")
        for m in range(2):
            data = b"".join(bytes(r) for r in c["records"][m])
            self.cpu.mem_write(BUFFER + BUFFER_STEP * m, data)

    def run_case(self, c):
        self.setup(c)
        self.writes = []
        self.notes = set()
        self.case = c
        self.call(ROUTINE, c["victim"])
        result = struct.unpack("<i", struct.pack("<I", self.cpu.reg_read(self.ax)))[0]
        final = {}
        for address, size, value in self.writes:
            for k in range(size):
                final[address + k] = (value >> (8 * k)) & 0xFF
        return result, final, list(self.calls), set(self.notes)


def encode(c, out):
    result, writes, calls, _ = out
    w = ",".join(f"{a:x}={v:x}" for a, v in sorted(writes.items())) or "-"
    return f"{c['seed']} {c['victim']} -> {result} {w} {','.join(calls) or '-'}"


HEADER = ("# seed victim -> answer writes(addr=byte, final values) calls. The seed draws the whole case (Lcg "
          "of tools/civil_war_check.py, replayed by engine::civil_war)\n")


def run(binary, count, seed0=88000):
    o = Original(binary)
    cases = [random_case(seed0 + 13 * i) for i in range(count)]
    outs = [o.run_case(c) for c in cases]
    return cases, [encode(c, out) for c, out in zip(cases, outs)], [out[3] for out in outs], \
        [out[0] for out in outs]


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
    cases, lines, notes, answers = run(binary, a.count)
    text = HEADER + "\n".join(lines) + "\n"
    kinds = {"gate_refused": 0, "no_free_civ": 0, "no_palace_city": 0, "creation_aborted": 0,
             "war": 0, "landmass_split": 0, "distance_split": 0, "units_visited": 0}
    for c, n, answer in zip(cases, notes, answers):
        if answer == 1:
            kinds["war"] += 1
            kinds["landmass_split"] += "landmass" in n
            kinds["distance_split"] += "distance" in n
            kinds["units_visited"] += "unit" in n
        elif not c["gate"]:
            kinds["gate_refused"] += 1
        elif "created" in n:
            kinds["creation_aborted"] += 1
        elif any(w == 0 and cc == 0 and i > 0 and i != -1 for i, (w, cc) in
                 enumerate(zip(c["w690e"], c["w6910"]))):
            kinds["no_palace_city"] += 1
        else:
            kinds["no_free_civ"] += 1
    report = {"source": "civ2.bak", "source_sha256": hashlib.sha256(binary).hexdigest(),
              "routine": "0x53b99f civil war", "cases": a.count, "outcomes": kinds,
              "declaration": " ".join(__doc__.split()),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "declaration"}))


if __name__ == "__main__":
    main()
