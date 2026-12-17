#!/usr/bin/env python3
"""Original capture dispatcher 0x53c765(city, captor, mode), its last part (#566): the partisans and the
ownership marks, from 0x53ed5f to 0x53f5db, executed from the unpatched civ2.bak under Unicorn.

Entered at 0x53ed5f with a fabricated frame (`tools/capture_effects_check.py`): the arguments city (-1 when it was
destroyed) and captor and mode, the locals victim `[ebp-0x80]`, recapture flag `[ebp-0x78]`, column
`[ebp-0x720]` and row `[ebp-0x72c]`. Unless the test `0x48bb52(victim, captor)` says otherwise, the city
survived and the capture is not a recapture, a victim with government 3 or 6, option byte `0x607690` or the advance
`0xf` raises **partisans** (unit type 9, `0x56a1c0`) on empty land tiles around the city: their number
follows the governments' and ranks' differences, the city size and four advances; each goes on the best free
tile of the 21 around (value by the terrain table `0x5d11f1`, plus the tile flags), and gets byte `+0x11` = 2
and, by a `rand()` against the captor's reputation (`0x5f68c6`) and the treaty bit `0x10`, flag `0x2000` in its
word `+6`. The part ends by marking the city (original owner byte `+0x0c` = victim, byte `+0x0d` = the
turn) and by calling wonder 14's hook `0x49d4f9(captor)` when it stands in the city. Run natively: the part,
`0x566ae2`, `0x4030f0`, `0x57012c`, `0x5706e4`, `0x570599`, `0x5700ff`, `0x570f15`, `0x56fff0`. Replaced
(recorded): the advance tests `0x49c820` and `0x48bb52` (the case), unit creation `0x56a1c0`
(`create:type:civ:x:y:map`, the case's slots), `0x56ae5b`, the notices and messages. The terrain table
`0x5d11f1`, the landing table `0x66f8c6` and the sweep offsets `0x5d1620`/`0x5d1650` are overwritten with
synthetic values. The vectors hold synthetic numbers only.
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

ENTRY, STOP = 0x53ED5F, 0x53F5DB
Lcg = ce.Lcg
UNITS, UNIT_STRIDE = 0x607C58, 40
OFFSET_X, OFFSET_Y = 0x5D1620, 0x5D1650
TERRAIN_VALUE, LANDING = 0x5D11F1, 0x66F8C6
GOV, RANKS, REP, TREATY = 0x5F68BD, 0x607772, 0x5F68C6, 0x5F68C8
OPTION = 0x607690
ADV_IDS = (0xF, 0x11, 0x22, 0x23)
EXTRA_CDECL = (0x48BB52, 0x49C820, 0x56A1C0, 0x56AE5B, 0x45A815, 0x436000, 0x49D4F9)
SIZES = (1, 2, 3, 5, 8, 12, 15, 20, 127, 200)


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
    recapture = g.below(5) == 0
    x = g.below(width)
    y = g.below(height)
    city = -1 if g.below(6) == 0 else 0
    size = SIZES[g.below(10)]
    gov = [(3, 6, 3, 6, 1, 2, 4, 5, 0)[g.below(9)] for _ in range(8)]
    ranks = [g.below(8) for _ in range(8)]
    humans = g.below(256) & g.below(256)
    net = (0, 0, 3, 4)[g.below(4)]
    battle = g.below(8) == 0
    current = g.below(8)
    turn = g.below(256)
    treaty = (0, 0x10, 0x2000)[g.below(3)]
    rep = g.below(12)
    option = (0, 0, 1, 255)[g.below(4)]
    ans = g.below(5) == 0
    adv = [[g.below(2) != 0 for _ in range(4)] for _ in range(8)]
    wonder14 = 0 if g.below(3) == 0 else -1
    offsets = [(g.below(7) - 3, g.below(7) - 3) for _ in range(20)]
    values = [g.below(9) - 2 for _ in range(16)]
    landing = [(-2 if g.below(5) == 0 else 0) for _ in range(16)]
    slots = [(-1 if g.below(10) == 0 else 1 + g.below(14)) for _ in range(24)]
    w16 = [g.below(65536) for _ in range(16)]
    count = (width // 2) * height + width // 2 + 2
    records = [[g.below(16) | (64 if g.below(5) == 0 else 0), g.below(256), g.below(256), g.below(4),
                g.below(256), g.below(256)] for _ in range(count)]
    return {"seed": seed, "w": width, "h": height, "flat": flat, "victim": victim, "captor": captor,
            "mode": mode, "recapture": recapture, "x": x, "y": y, "city": city, "size": size, "gov": gov,
            "ranks": ranks, "humans": humans, "net": net, "battle": battle, "current": current,
            "turn": turn, "treaty": treaty, "rep": rep, "option": option, "ans": ans, "adv": adv,
            "wonder14": wonder14, "offsets": offsets, "values": values, "landing": landing,
            "slots": slots, "w16": w16, "records": records, "rng": g, "wonders": [-1] * 28,
            "target": 0, "cities": []}


class Original(ce.Original):
    ENTRY, STOP, ALT_STOPS = ENTRY, STOP, ()

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE, UC_HOOK_MEM_WRITE
        self.cpu.hook_add(UC_HOOK_MEM_WRITE, self._write, begin=UNITS, end=UNITS + UNIT_STRIDE * 16 - 1)
        for address in EXTRA_CDECL:
            if address not in sc.CDECL:
                self.cpu.hook_add(UC_HOOK_CODE, self._stub(address, 0), begin=address, end=address)

    def _stub(self, address, pop):
        if address not in EXTRA_CDECL and address != 0x444A28:
            return super()._stub(address, pop)

        def hook(cpu, _a, _s, _u):
            esp = cpu.reg_read(self.sp)
            a = struct.unpack("<5i", cpu.mem_read(esp + 4, 20))
            c = self.case
            result = 0
            if address == 0x48BB52:
                result = int(c["ans"])
            elif address == 0x49C820:
                result = int(c["adv"][a[0] & 7][ADV_IDS.index(a[1])]) if a[1] in ADV_IDS else 0
            elif address == 0x56A1C0:
                self.calls.append(f"create:{a[0]}:{a[1]}:{a[2]}:{a[3]}:{a[4]}")
                result = c["slots"][self.created % len(c["slots"])]
                self.created += 1
            elif address == 0x56AE5B:
                self.calls.append(f"assign:{a[0]}:{a[1]}")
            elif address == 0x45A815:
                self.calls.append("ui:45a815")
            elif address == 0x436000:
                self.calls.append(f"partisan_box:{a[1]}")
            elif address == 0x49D4F9:
                self.calls.append(f"wonder14:{a[0]}")
            elif address == 0x444A28:
                result = c["wonder14"] if a[0] == 0xE else -1
            ret = struct.unpack("<I", cpu.mem_read(esp, 4))[0]
            cpu.reg_write(self.ax, result & 0xFFFFFFFF)
            cpu.reg_write(self.sp, esp + 4 + pop)
            cpu.reg_write(self.ip, ret)
        return hook

    def setup(self, c):
        self.reset()
        self.created = 0
        self.w(ce.NET, c["net"], "<B")
        self.w(sc.CUR_MAP, 0, "<i")
        self.w(sc.MAP_W, c["w"], "<h")
        self.w(0x6705A2, c["h"], "<h")
        self.w(sc.GAME_FLAGS, 0x8000 if c["flat"] else 0, "<H")
        self.w(ce.TURN, c["turn"], "<h")
        self.w(ce.HUMANS, c["humans"], "<B")
        self.w(ce.CURRENT, c["current"], "<i")
        self.w(ce.BATTLE, int(c["battle"]), "<h")
        self.w(OPTION, c["option"], "<B")
        for civ in range(8):
            self.w(GOV + civ * ce.CIV, c["gov"][civ], "<B")
            self.w(RANKS + civ, c["ranks"][civ], "<B")
            self.w(REP + civ * ce.CIV, c["rep"], "<B")
        self.w(TREATY + c["victim"] * ce.CIV + c["captor"] * 4, c["treaty"], "<I")
        for i, (dx, dy) in enumerate(c["offsets"]):
            self.w(OFFSET_X + i, dx, "<b")
            self.w(OFFSET_Y + i, dy, "<b")
        for t in range(16):
            self.w(TERRAIN_VALUE + 24 * t, c["values"][t], "<b")
            self.w(LANDING + 24 * t, c["landing"][t], "<b")
        self.cpu.mem_write(ce.CITIES, bytes(ce.CITY * 16))
        rec = bytearray(ce.CITY)
        struct.pack_into("<hhh", rec, 0, c["x"], c["y"], 0)
        rec[0x0A], rec[0x0B] = c["victim"], c["size"]
        struct.pack_into("<I", rec, 0x56, 1000)
        self.cpu.mem_write(ce.CITIES, bytes(rec))
        self.w(ce.CITY_COUNT, 1, "<h")
        for i, w in enumerate(c["w16"]):
            self.w(UNITS + UNIT_STRIDE * i + 0x06, w, "<H")
        self.w(ce.ACTIVE_PTR, ce.BUFFER, "<I")
        self.cpu.mem_write(ce.BUFFER, b"".join(bytes(r) for r in c["records"]))

    def run_case(self, c):
        self.setup(c)
        self.writes = []
        self.case = c
        self.calls = []
        self.stopped = None
        self.cpu.mem_write(ce.FRAME, struct.pack("<I", sc.SENTINEL))
        frame = {0x08: c["city"], 0x0C: c["captor"], 0x10: c["mode"], -0x80: c["victim"],
                 -0x78: int(c["recapture"]), -0x720: c["x"], -0x72C: c["y"]}
        for off, v in frame.items():
            self.cpu.mem_write(ce.FRAME + off, struct.pack("<i", v))
        self.cpu.reg_write(self.bp, ce.FRAME)
        self.cpu.reg_write(self.sp, ce.FRAME - 0x780)
        self.cpu.emu_start(ENTRY, sc.SENTINEL, count=3_000_000)
        assert self.stopped == STOP, f"seed {c['seed']} stopped at {self.cpu.reg_read(self.ip):#x}"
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
          "tools/capture_partisans_check.py, replayed by engine::capture_partisans); entry at 0x53ed5f with a "
          "fabricated frame, stop at 0x53f5db\n")


def run(binary, count, seed0=99000):
    o = Original(binary)
    cases = [random_case(seed0 + 31 * i) for i in range(count)]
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
    kinds = {"marked": 0, "partisans_raised": 0, "partisans_total": 0, "flagged": 0, "created_failed": 0,
             "wonder14": 0, "skipped_destroyed": 0, "skipped_recapture": 0, "network_notice": 0}
    for c, (writes, calls) in zip(cases, outs):
        made = [x for x in calls if x.startswith("create:")]
        kinds["marked"] += (ce.CITIES + 0x0C) in writes
        kinds["partisans_raised"] += bool(made)
        kinds["partisans_total"] += len(made)
        kinds["created_failed"] += sum(1 for k in range(len(made)) if c["slots"][k % len(c["slots"])] < 0)
        kinds["flagged"] += any(a in writes for a in range(UNITS + 0x06, UNITS + UNIT_STRIDE * 16, UNIT_STRIDE))
        kinds["wonder14"] += any(x.startswith("wonder14:") for x in calls)
        kinds["skipped_destroyed"] += c["city"] < 0
        kinds["skipped_recapture"] += c["recapture"]
        kinds["network_notice"] += any(x.startswith(("msg:84", "net:1f")) for x in calls)
    report = {"source": "civ2.bak", "source_sha256": hashlib.sha256(binary).hexdigest(),
              "routine": "0x53c765 last part, 0x53ed5f to 0x53f5db", "cases": a.count,
              "outcomes": kinds, "declaration": " ".join(__doc__.split()),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "declaration"}))


if __name__ == "__main__":
    main()
