#!/usr/bin/env python3
"""Original capture dispatcher 0x53c765(city, captor, mode), its fourth part (#566): the technology
plunder and the victim's units, from 0x53e6db to 0x53e8b5 (0x53ed5f when the city was destroyed),
executed from the unpatched civ2.bak under Unicorn.

Entered at 0x53e6db with a fabricated frame (`tools/capture_effects_check.py`): the part reads the
arguments city and captor (the city may be -1 after a destruction, which skips the units) and the local
victim `[ebp-0x80]`. It calls the technology pick `0x53b26b(captor, victim)` unless both option words
`0x607640 & 0x80` and `0x5f5e50 & 0x20` are set (recorded: `steal:captor:victim`), then walks the unit table
from the last slot down for every live unit of the victim supported by the captured city (home byte):
a unit of type 9 loses its home (0xff); under a human victim, or when the unit's tile holds no other city
of the map, or holds only the captured one, the unit is deleted (`0x56c652`, recorded as `delete:slot:1`,
the probe marking the slot dead as the original's deletion does, which restarts the walk from the top);
under a computer victim a unit of role 1 (the type table's byte `+0x12` is the role, not the domain; first written as "ship") alone in its stack
(`0x56b92f`, run) is rehomed to the city on its tile, any other unit is deleted and that city's flag
`0x20` is set. Run unchanged: the part, `0x42fe9b`, `0x57042e` and the tile accessors, `0x56b92f`,
`0x56909a`, `0x568fdf`. The vectors hold synthetic numbers only.
"""

import argparse
import hashlib
import json
import os
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import capture_effects_check as ce  # noqa: E402
import steal_tech_check as sc  # noqa: E402

ENTRY, STOP, ALT = 0x53E6DB, 0x53E8B5, 0x53ED5F
UNITS, UNIT_STRIDE, UNIT_COUNT = 0x607C58, 40, 0x607666
TYPES = 0x5F4700
OPT_A, OPT_B = 0x607640, 0x5F5E50
Lcg = ce.Lcg
FLAGS = (0x00, 0x01, 0x02, 0x03, 0x42, 0xC2, 0x82)
KINDS = (9, 9, 1, 2, 3, 4, 5, 6, 7, 12)
REGIONS = ((UNITS, UNITS + UNIT_STRIDE * 16), (ce.CITIES, ce.CITIES + ce.CITY * 16))


def tile(g):
    flags = FLAGS[g.below(7)] if g.below(2) else g.below(256)
    return [g.below(256), flags, g.below(256), g.below(4), g.below(256), g.below(256)]


def random_case(seed):
    g = Lcg(seed)
    width = 2 * (3 + g.below(3))
    height = 4 + g.below(3)
    victim = 1 + g.below(7)
    captor = g.below(8)
    if captor == victim:
        captor = (captor + 1) % 8
    kind = g.below(4)
    humans = (1 << victim) if kind == 0 else (g.below(256) & ~(1 << victim) if kind == 1 else g.below(256))
    opt_a = g.below(256)
    opt_b = g.below(256)
    domains = [g.below(3) for _ in range(16)]
    ncity = 2 + g.below(6)
    cities = []
    for _ in range(ncity):
        cities.append({"x": g.below(width), "y": g.below(height), "map": 1 if g.below(8) == 0 else 0,
                       "owner": victim if g.below(10) < 7 else g.below(8), "live": g.below(8) != 0,
                       "flags": g.below(256)})
    target = g.below(ncity)
    cities[target].update(owner=victim, live=True, map=0)
    city = -1 if g.below(6) == 0 else target
    count = (width // 2) * height + width // 2 + 2
    records = [[tile(g) for _ in range(count)] for _ in range(2)]
    for c in cities:
        index = (width // 2) * c["y"] + (c["x"] >> 1)
        rec = records[c["map"]][index]
        if g.below(4) != 0:
            rec[1] = (rec[1] & ~0xC2) | 0x02
        nibble = c["owner"] if g.below(4) != 0 else 0xF
        rec[5] = (rec[5] & 0x0F) | (nibble << 4)
    nunit = g.below(11)
    units = []
    for _ in range(nunit):
        if g.below(2):
            k = cities[g.below(ncity)]
            x, y = k["x"], k["y"]
        else:
            x, y = g.below(width), g.below(height)
        umap = 1 if g.below(8) == 0 else 0
        owner = victim if g.below(10) < 7 else g.below(8)
        utype = KINDS[g.below(10)]
        home = (0xFF if g.below(5) == 0 else (target if g.below(3) else g.below(ncity)))
        live = g.below(7) != 0
        units.append({"x": x, "y": y, "map": umap, "owner": owner, "type": utype, "home": home,
                      "live": live, "prev": -1, "next": -1})
    order = list(range(nunit))
    for k in range(nunit - 1, 0, -1):
        j = g.below(k + 1)
        order[k], order[j] = order[j], order[k]
    last = {}
    for i in order:
        u = units[i]
        if not u["live"]:
            continue
        key = (u["x"], u["y"], u["map"], u["owner"])
        if key in last:
            u["prev"] = last[key]
            units[last[key]]["next"] = i
        last[key] = i
    return {"seed": seed, "w": width, "h": height, "victim": victim, "captor": captor, "city": city,
            "humans": humans, "opt_a": opt_a, "opt_b": opt_b, "domains": domains, "cities": cities,
            "records": records, "units": units, "mode": 0}


class Original(ce.Original):
    ENTRY, STOP, ALT_STOPS = ENTRY, STOP, (ALT,)

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE, UC_HOOK_MEM_WRITE
        self.cpu.hook_add(UC_HOOK_MEM_WRITE, self._write, begin=UNITS, end=UNITS + UNIT_STRIDE * 16 - 1)
        for address in (0x53B26B,):
            self.cpu.hook_add(UC_HOOK_CODE, self._stub(address, 0), begin=address, end=address)

    def _stop(self, case):
        if case == sc.ESCAPE_STOP:  # the base harness stops at the Spy's list; this part calls it
            return lambda *_: None
        return super()._stop(case)

    def _stub(self, address, pop):
        if address == 0x53B26B:
            def pick(cpu, _a, _s, _u):
                esp = cpu.reg_read(self.sp)
                a = struct.unpack("<2i", cpu.mem_read(esp + 4, 8))
                self.calls.append(f"steal:{a[0]}:{a[1]}")
                cpu.reg_write(self.ax, 0)
                cpu.reg_write(self.ip, struct.unpack("<I", cpu.mem_read(esp, 4))[0])
                cpu.reg_write(self.sp, esp + 4)
            return pick
        if address == 0x56C652:
            def delete(cpu, _a, _s, _u):
                esp = cpu.reg_read(self.sp)
                a = struct.unpack("<2i", cpu.mem_read(esp + 4, 8))
                self.calls.append(f"delete:{a[0]}:{a[1]}")
                cpu.mem_write(UNITS + UNIT_STRIDE * a[0] + 0x1E, bytes(4))
                self.writes.append((UNITS + UNIT_STRIDE * a[0] + 0x1E, 4, 0))
                cpu.reg_write(self.ax, 0)
                cpu.reg_write(self.ip, struct.unpack("<I", cpu.mem_read(esp, 4))[0])
                cpu.reg_write(self.sp, esp + 4)
            return delete
        return super()._stub(address, pop)

    def setup(self, c):
        self.reset()
        self.w(sc.CUR_MAP, 0, "<i")
        self.w(sc.MAP_W, c["w"], "<h")
        self.w(0x6705A2, c["h"], "<h")
        self.w(ce.HUMANS, c["humans"], "<B")
        self.w(OPT_A, c["opt_a"], "<H")
        self.w(OPT_B, c["opt_b"], "<H")
        for t, d in enumerate(c["domains"]):
            self.w(TYPES + 40 * t + 0x12, d, "<b")
        self.cpu.mem_write(ce.CITIES, bytes(ce.CITY * 16))
        for slot, k in enumerate(c["cities"]):
            rec = bytearray(ce.CITY)
            struct.pack_into("<hhh", rec, 0, k["x"], k["y"], k["map"])
            struct.pack_into("<I", rec, 6, k["flags"])
            rec[0x0A] = k["owner"]
            struct.pack_into("<I", rec, 0x56, 1000 + slot if k["live"] else 0)
            self.cpu.mem_write(ce.CITIES + ce.CITY * slot, bytes(rec))
        self.w(ce.CITY_COUNT, len(c["cities"]), "<h")
        table = bytearray(UNIT_STRIDE * len(c["units"]))
        for i, u in enumerate(c["units"]):
            base = UNIT_STRIDE * i
            struct.pack_into("<HHH", table, base, u["x"], u["y"], u["map"])
            table[base + 8] = u["type"]
            table[base + 9] = u["owner"]
            table[base + 0x12] = u["home"]
            struct.pack_into("<HH", table, base + 0x1A, u["prev"] & 0xFFFF, u["next"] & 0xFFFF)
            if u["live"]:
                struct.pack_into("<I", table, base + 0x1E, 1000 + i)
        self.cpu.mem_write(UNITS, bytes(table))
        self.w(UNIT_COUNT, len(c["units"]), "<h")
        self.w(ce.ACTIVE_PTR, ce.BUFFER, "<I")
        self.w(0x6762E8 + 4, ce.BUFFER + 0x10000, "<I")
        for m in range(2):
            self.cpu.mem_write(ce.BUFFER + 0x10000 * m, b"".join(bytes(r) for r in c["records"][m]))

    def run_case(self, c):
        self.setup(c)
        self.writes = []
        self.case = c
        self.calls = []
        self.stopped = None
        self.cpu.mem_write(ce.FRAME, struct.pack("<I", sc.SENTINEL))
        for off, v in {0x08: c["city"], 0x0C: c["captor"], 0x10: c["mode"], -0x80: c["victim"]}.items():
            self.cpu.mem_write(ce.FRAME + off, struct.pack("<i", v))
        self.cpu.reg_write(self.bp, ce.FRAME)
        self.cpu.reg_write(self.sp, ce.FRAME - 0x780)
        self.cpu.emu_start(ENTRY, sc.SENTINEL, count=3_000_000)
        assert self.stopped in (STOP, ALT), f"seed {c['seed']} stopped at {self.cpu.reg_read(self.ip):#x}"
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
          "tools/capture_units_check.py, replayed by engine::capture_units); entry at 0x53e6db with a "
          "fabricated frame, stop at 0x53e8b5 (0x53ed5f for a destroyed city)\n")


def run(binary, count, seed0=95000):
    o = Original(binary)
    cases = [random_case(seed0 + 23 * i) for i in range(count)]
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
    kinds = {"technology_pick": 0, "destroyed_city_skip": 0, "units_deleted": 0, "homes_cleared": 0,
             "ships_rehomed": 0, "city_flagged": 0, "restarts": 0}
    for c, (writes, calls) in zip(cases, outs):
        kinds["technology_pick"] += any(x.startswith("steal:") for x in calls)
        kinds["destroyed_city_skip"] += c["city"] < 0
        kinds["units_deleted"] += sum(x.startswith("delete:") for x in calls)
        kinds["homes_cleared"] += any(writes.get(UNITS + UNIT_STRIDE * i + 0x12) == 0xFF and u["home"] != 0xFF
                                      for i, u in enumerate(c["units"]))
        kinds["ships_rehomed"] += any(writes.get(UNITS + UNIT_STRIDE * i + 0x12, 0xFF) not in (0xFF, u["home"])
                                      for i, u in enumerate(c["units"]))
        kinds["city_flagged"] += any((ce.CITIES + ce.CITY * i + 6) in writes for i in range(len(c["cities"])))
        kinds["restarts"] += sum(x.startswith("delete:") for x in calls) > 1
    report = {"source": "civ2.bak", "source_sha256": hashlib.sha256(binary).hexdigest(),
              "routine": "0x53c765 fourth part, 0x53e6db to 0x53e8b5", "cases": a.count,
              "outcomes": kinds, "declaration": " ".join(__doc__.split()),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "declaration"}))


if __name__ == "__main__":
    main()
