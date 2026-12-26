#!/usr/bin/env python3
"""How the original tells a save of a scenario being played from a scenario file (#874), executed from the unpatched
civ2.bak under Unicorn.

Every context runs one game's way through the original's own fragments, the words of each handed to the next:

  45f9aa..45fb7b  the writer: "Save as scenario" sets flag 0x40 of 0x607640, any other save clears it
  4615b4..461650  the loader: 0x40 or 0x80 leaves 0x80; 0x40 also clears 0x10; 0x40 itself never stays
  461d10..461d7b  the loader: the resume civ 0x5d1570 is the player, for either kind of file
  4189d4..4189e9  the end of the scenario's own start: the restart word 0x5d4fa0 is 1 (no other way of loading sets it)
  4744ed..        the round: are its turn-start events asked
  474b62..        the civ's turn: its turn-start step 0x4725c8, or straight to its orders

Run unchanged: those fragments. Replaced: the test of an advance 0x49c820 and the bit count 0x566a96 in the writer's
scenario branch (they fill the advances' tables, not the flags). The report adds file evidence of the installed files: the kind
of each, its events' marks, and the spent bytes its units hold. The vectors hold numbers only.

  CIVTOT_HOME=... python3 tools/scenario_resume_check.py --report docs/evidence/scenario-resume.json \\
      --vectors docs/evidence/scenario-resume-vectors.txt
"""
import argparse
import collections
import hashlib
import json
import os
import random
import struct
from pathlib import Path

from map_transit_check import STACK, Machine

FLAGS, RESUME, RESTART, EVENTS_ON, MODE = 0x607640, 0x5D1570, 0x5D4FA0, 0x5D0A0C, 0x607652
PLAYER, HUMANS, FRAME = 0x67A6E0, 0x60765B, 0x118000
ROUND = {0x474516: "asked", 0x474574: "not asked"}
TURN = {0x474BB9: "turn start", 0x474BC8: "orders", 0x474B9A: "turn start"}


class Original(Machine):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn.x86_const import UC_X86_REG_EBP
        self.bp = UC_X86_REG_EBP
        self.cpu.mem_map(0x110000, 0x10000)
        for address in (0x49C820, 0x566A96, 0x47DD64):
            self.hook(address, lambda *_: self.back(0))
        self.stops = ()
        for address in {**ROUND, **TURN}:
            self.hook(address, lambda _, at, *__: at in self.stops and self.cpu.emu_stop())
        self.cpu.ctl_flush_tb()

    def fragment(self, start, *stops):
        self.cpu.reg_write(self.sp, FRAME - 0x4000)
        self.cpu.reg_write(self.bp, FRAME)
        self.stops = stops if len(stops) > 1 else ()
        self.cpu.emu_start(start, stops[0] if len(stops) == 1 else 0x100000, count=200_000)
        at = self.cpu.reg_read(self.ip)
        assert at in stops, (hex(start), hex(at))
        return at

    def way(self, case):
        self.reset()
        self.cpu.mem_write(FRAME - 0x4000, bytes(0x4100))
        self.w(FLAGS, case["flags"], "<H")
        self.w(FRAME + 0xC, case["as_scenario"])
        self.fragment(0x45F9AA, 0x45FB7B)
        written = self.r(FLAGS, "<H")
        self.fragment(0x4615B4, 0x461650)
        loaded = self.r(FLAGS, "<H")
        self.w(MODE, 0, "<B")
        self.w(PLAYER, case["player"])
        self.w(RESUME, 0xEE, "<B")
        self.fragment(0x461D10, 0x461D7B)
        assert self.r(RESUME, "<B") == case["player"] and self.r(EVENTS_ON) == 0
        if case["begun"]:
            self.fragment(0x4189D4, 0x4189E9)
        assert self.r(RESTART) == int(case["begun"])
        self.w(EVENTS_ON, case["events"])
        asked = ROUND[self.fragment(0x4744ED, *ROUND)]
        self.w(HUMANS, 1 << case["player"], "<B")
        self.w(FRAME - 0x6AC, case["player"])
        step = TURN[self.fragment(0x474B62, *TURN)]
        return written, loaded, asked, step


def movement(home):
    """File evidence: what each installed file is, and the spent bytes of its living units by owner."""
    out = {}
    for path in sorted(home.rglob("*")):
        if path.suffix.lower() not in (".sav", ".scn", ".net") or not path.is_file():
            continue
        data = path.read_bytes()
        if data[:8] != b"CIVILIZE":
            continue
        g = lambda fmt, at: struct.unpack_from(fmt, data, at)[0]
        version, flags = g("<H", 10), g("<H", 660)
        at = 29900 + 14 * g("<I", 29896)
        head = struct.unpack_from("<8h", data, at)
        units = at + 16 + ((14 if version == 0x33 else 13) * head[2] + 2) * (head[7] + 1) + 2 * head[5] * head[6] + 10240
        spent = collections.Counter(data[units + 40 * u + 10] for u in range(g("<H", 698)) if g("<I", units + 40 * u + 30))
        leaders = 1 if data[678] == 0 else data[687].bit_count()
        at = units + 40 * g("<H", 698) + 92 * g("<H", 700) + 1453 + 60 * leaders + (100 if flags & 0xC0 else 0) + 340
        events = None
        if data[at:at + 4] == b"EVNT":
            records = [struct.unpack_from("<3I", data, at + 8 + 276 * k) for k in range(g("<I", at + 4))]
            events = {"records": len(records), "spent": sum(bool(a & 0x20000000) for _, a, _ in records),
                      "active": sum(bool(m & 0xA0000000) for _, _, m in records),
                      "init_flags": sum(t == 0 for t, _, _ in records)}
        out[path.relative_to(home).as_posix()] = {
            "version": hex(version), "flags": hex(flags), "turn": g("<h", 668), "events": events,
            "kind": "scenario file" if flags & 0x40 else "scenario being played" if flags & 0x80 else "ordinary game",
            "spent_bytes": {str(k): v for k, v in sorted(spent.items())}}
        suffix = path.suffix.lower()
        assert (suffix == ".scn") == bool(flags & 0x40), path
    return out


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=2000)
    p.add_argument("--seed", type=int, default=874)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    o, rng, lines, tally = Original(binary), random.Random(a.seed), [], collections.Counter()
    for _ in range(a.count):
        scenario = rng.random() < 0.4
        case = {"flags": rng.choice((0, 0x80, 0xD0, 0x50, rng.randrange(0x10000))), "as_scenario": int(scenario),
                "begun": scenario, "player": rng.randrange(1, 8), "events": int(rng.random() < 0.7)}
        written, loaded, asked, step = o.way(case)
        assert bool(written & 0x40) == scenario and not loaded & 0x40, case
        assert step == ("turn start" if scenario else "orders"), case
        assert asked == ("asked" if scenario and case["events"] else "not asked"), case
        kind = "scenario file" if scenario else "scenario being played" if written & 0x80 else "ordinary game"
        tally[f"{kind}: {step}"] += 1
        lines.append(f"{case['flags']} {case['as_scenario']} {case['player']} {written} {loaded} {int(step == 'orders')} "
                     f"{int(asked == 'asked')} {case['events']}")
    text = ("# flags in play, saved as a scenario, player -> flags in the file, flags after loading, resumes without a turn start, "
            "asks the round's events (of: events in play)\n" + "\n".join(lines) + "\n")
    report = {"probe": "tools/scenario_resume_check.py", "source": "civ2.bak, Test of Time 1.1, unpatched",
              "source_sha256": hashlib.sha256(binary).hexdigest(), "evidence": "native probe; files: file evidence",
              "declaration": " ".join(__doc__.split("  CIVTOT_HOME")[0].split()), "contexts": len(lines), "seed": a.seed,
              "tally": dict(sorted(tally.items())),
              "static": ["0x4639bf loads both kinds; 0x4bb14d (Load Game) asks it for a game, 0x418316 and its like for a scenario",
                         "0x463fb9 asks the SCENARIOLOADED events after every load, of a game too",
                         "0x4638e8 reads the event file beside the scenario only where the loaded file carried no EVNT block"],
              "files": movement(home),
              "not_tested": ["a running game", "the menus that choose between the two ways", "multiplayer files",
                             "ToTPP, whose movement multipliers change what a spent byte counts"],
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=1) + "\n")
    print(json.dumps({"tally": report["tally"], "files": len(report["files"])}, indent=1))


if __name__ == "__main__":
    main()
