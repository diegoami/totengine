#!/usr/bin/env python3
"""Original capture dispatcher 0x53c765(city, captor, mode), its third part (#566): the notices and
the allies' reactions, from 0x53dee9 to 0x53e6db, executed from the unpatched civ2.bak under Unicorn.

Like `tools/capture_effects_check.py` (whose frame trick and stubs it reuses) the probe enters the
routine at 0x53dee9 with a fabricated frame: this part reads the arguments (city, captor), the locals
victim `[ebp-0x80]`, loot `[ebp-0x70]`, column `[ebp-0x720]` and row `[ebp-0x72c]` and nothing else
from the first parts (the city argument may be -1 after a destruction). It writes **nothing**: it is
the announcement of the capture. Humans (a captor or a victim) get the capture notice and its network
messages; otherwise each human civ is told, by the treaty words (`0x5f68c8`: war bits, the alliance bit
and the contact bits) and the wonder tests `0x444a61`, that its ally was attacked or an enemy of its ally
captured a city. The replay compares the order of the recorded calls (`ui:ADDR`, `net:`, `msg:`).
The wonder tests are answered by the case. The vectors hold synthetic numbers only.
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

ENTRY, STOP = 0x53DEE9, 0x53E6DB
Lcg = ce.Lcg
BITS = (0x8, 0x80, 0x800, 0x100000, 0x2000, 0x1, 0x10)


def word(g):
    w = 0
    for b in BITS:
        if g.below(3) == 0:
            w |= b
    return w


def random_case(seed):
    g = Lcg(seed)
    victim = 1 + g.below(7)
    captor = g.below(8)
    if captor == victim:
        captor = (captor + 1) % 8
    city = g.below(8) if g.below(8) else -1
    x = g.below(10)
    y = g.below(8)
    loot = (0, 7, 300, 4000)[g.below(4)]
    kind = g.below(4)
    humans = (1 << g.below(8)) if kind == 0 else (g.below(256) if kind == 1 else g.below(256) & g.below(256))
    alive = g.below(256) | g.below(256)
    current = g.below(8)
    net = (0, 0, 3, 4)[g.below(4)]
    battle = g.below(10) == 0
    treaty = [[word(g) for _ in range(8)] for _ in range(8)]
    w18 = [g.below(4) == 0 for _ in range(8)]
    w9 = [g.below(4) == 0 for _ in range(8)]
    return {"seed": seed, "victim": victim, "captor": captor, "city": city, "x": x, "y": y,
            "loot": loot, "humans": humans, "alive": alive, "current": current, "net": net,
            "battle": battle, "treaty": treaty, "w18": w18, "w9": w9, "rng": g, "mode": 0,
            "cities": [], "target": 0, "wonders": [-1] * 28, "wonder_tests": {0x18: w18, 9: w9}}


class Original(ce.Original):
    ENTRY, STOP = ENTRY, STOP

    def setup(self, c):
        self.reset()
        self.w(ce.NET, c["net"], "<B")
        self.w(ce.ALIVE, c["alive"], "<B")
        self.w(ce.HUMANS, c["humans"], "<B")
        self.w(ce.CURRENT, c["current"], "<i")
        self.w(ce.BATTLE, int(c["battle"]), "<h")
        for a in range(8):
            for b in range(8):
                self.w(sc.TREATY + a * ce.CIV + 4 * b, c["treaty"][a][b], "<I")

    def run_case(self, c):
        self.setup(c)
        self.writes = []
        self.case = c
        self.calls = []
        self.stopped = None
        frame = {0x08: c["city"], 0x0C: c["captor"], 0x10: c["mode"]}
        locals_ = {-0x80: c["victim"], -0x70: c["loot"], -0x720: c["x"], -0x72C: c["y"]}
        self.cpu.mem_write(ce.FRAME, struct.pack("<I", sc.SENTINEL))
        for off, v in {**frame, **locals_}.items():
            self.cpu.mem_write(ce.FRAME + off, struct.pack("<i", v))
        self.cpu.reg_write(self.bp, ce.FRAME)
        self.cpu.reg_write(self.sp, ce.FRAME - 0x780)
        self.cpu.emu_start(self.ENTRY, sc.SENTINEL, count=3_000_000)
        assert self.stopped == self.STOP, f"seed {c['seed']} stopped at {self.cpu.reg_read(self.ip):#x}"
        assert not self.writes, f"seed {c['seed']} wrote {self.writes[:3]}"
        return {}, list(self.calls)


def encode(c, out):
    return f"{c['seed']} -> {','.join(out[1]) or '-'}"


HEADER = ("# seed -> calls. The seed draws the whole case (Lcg of tools/capture_notices_check.py, replayed by "
          "engine::capture_notices); entry at 0x53dee9 with a fabricated frame, stop at 0x53e6db; nothing is written\n")


def run(binary, count, seed0=93000):
    o = Original(binary)
    cases = [random_case(seed0 + 19 * i) for i in range(count)]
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
    kinds = {"battle_silent": 0, "capture_notice": 0, "capture_messages": 0, "ally_notices": 0,
             "ally_notice_network": 0, "no_announcement": 0, "map_centred": 0}
    for c, (_, calls) in zip(cases, outs):
        joined = ",".join(calls)
        kinds["battle_silent"] += c["battle"] and not calls
        kinds["capture_notice"] += "ui:41b080" in calls
        kinds["capture_messages"] += any(x.startswith("msg:93") for x in calls)
        kinds["ally_notices"] += "ui:47a074,ui:40cef0,ui:40cfc0,ui:40cef0" in joined or \
            "ui:47a074,ui:40cef0,ui:47a074,ui:40cef0" in joined
        kinds["ally_notice_network"] += any(x.startswith(("net:1c", "net:1d", "net:1e")) for x in calls)
        kinds["no_announcement"] += not calls
        kinds["map_centred"] += "ui:467d19" in calls
    report = {"source": "civ2.bak", "source_sha256": hashlib.sha256(binary).hexdigest(),
              "routine": "0x53c765 third part, 0x53dee9 to 0x53e6db", "cases": a.count,
              "outcomes": kinds, "declaration": " ".join(__doc__.split()),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "declaration"}))


if __name__ == "__main__":
    main()
