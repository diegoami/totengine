#!/usr/bin/env python3
"""Which word ends a scenario (#875), executed from the unpatched civ2.bak under Unicorn.

The original keeps two words that were once taken for one: 0x60764c (file @672) and 0x5f5ea8 (@88 of the scenario
parameters 0x5f5e50). Every context, of an installed file or synthetic, runs the original's own fragments in turn:

  4615b4..461650  the loader settles the scenario flags of 0x607640
  461b5e..461bc5  the loader reads the 100 bytes of parameters, or clears them (0x46d730)
  4183e8..418422  the briefing's end date, taken where it is handed to the date's writer 0x41b220
  473e70          the round's date test, whole, for every turn 0..700: the turn it warns and the turn it ends on
  551ef5..551f10  a spaceship's launch writes 0x60764c

Run unchanged: those fragments, the year routine 0x46da89 and its clamp, and 0x46d730 but for its file helpers. Replaced:
the reader 0x5b3810 (the bytes of the case), the name, box and network helpers of 0x473e70 (the box key is recorded), and
the file helpers 0x5b1920 and 0x5b1950 of 0x46d730. The report names files and numbers, the vectors hold numbers only.

  CIVTOT_HOME=... python3 tools/scenario_deadline_check.py --report docs/evidence/scenario-deadline.json \\
      --vectors docs/evidence/scenario-deadline-vectors.txt --files docs/evidence/scenario-deadline-files.txt
"""
import argparse
import hashlib
import json
import os
import random
import struct
from pathlib import Path

from map_transit_check import STACK, Machine

FLAGS, TURN, YEAR, LAUNCH, DIFFICULTY = 0x607640, 0x607648, 0x60764A, 0x60764C, 0x607658
PARAMETERS, INCREMENT, START, LIMIT, REASON = 0x5F5E50, 0x5F5EA4, 0x5F5EA6, 0x5F5EA8, 0x5F46F4
FRAME = 0x118000                # the loader's own frame, in a page of its own
BOXES = {0x5D51F8: "warn", 0x5D5208: "end", 0x5D5214: "warn2000", 0x5D5220: "end2020"}
TURNS = 701


class Original(Machine):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn.x86_const import UC_X86_REG_EBP
        self.bp = UC_X86_REG_EBP
        self.cpu.mem_map(0x110000, 0x10000)
        self.block, self.box, self.shown = b"", None, None
        self.hook(0x5B3810, lambda *_: self.read())
        self.hook(0x40CF90, lambda *_: self.boxed())
        for address in (0x479F98, 0x479F00, 0x40CEF0, 0x5B1920, 0x5B1950):
            self.hook(address, lambda *_: self.back(0))
        self.hook(0x41B220, lambda *_: self.print())
        self.cpu.ctl_flush_tb()

    def read(self):
        to, size, count, _ = self.args(4)
        assert (to, size, count) == (PARAMETERS, 100, 1), hex(to)
        self.cpu.mem_write(to, self.block)
        self.back(1)

    def boxed(self):
        self.box = BOXES[self.args(1)[0]]
        self.back(0)

    def print(self):
        self.shown = self.args(1)[0]
        self.back(0)

    def fragment(self, start, stop):
        self.cpu.reg_write(self.sp, STACK)
        self.cpu.emu_start(start, stop, count=100_000)
        assert self.cpu.reg_read(self.ip) == stop, hex(self.cpu.reg_read(self.ip))

    def load(self, case):
        """The loader's two fragments: the words as they stand when the game starts."""
        self.reset()
        self.block = case["block"]
        self.cpu.reg_write(self.bp, FRAME)
        self.cpu.mem_write(FRAME - 0x1A00, bytes(0x1A00))
        self.w(PARAMETERS, 0x5A5A5A5A)
        self.w(LIMIT, 0x5A5A, "<h")
        for address, value in ((FLAGS, case["flags"]), (TURN, case["turn"]), (YEAR, case["year"]),
                               (LAUNCH, case["launch"])):
            self.w(address, value, "<H" if address == FLAGS else "<h")
        self.w(DIFFICULTY, case["difficulty"], "<B")
        self.fragment(0x4615B4, 0x461650)
        self.fragment(0x461B5E, 0x461BC5)
        return {"flags": self.r(FLAGS, "<H"), "limit": self.r(LIMIT, "<h"), "launch": self.r(LAUNCH, "<h"),
                "year": self.r(YEAR, "<h")}

    def briefing(self):
        self.shown = None
        self.fragment(0x4183E8, 0x418422)
        return self.shown

    def rounds(self):
        """The date test after each round close, the year computed as the round does."""
        seen = {}
        flags = self.r(FLAGS, "<H")
        for turn in range(TURNS):
            self.w(TURN, turn, "<h")
            self.w(YEAR, self.call(0x46DA89, turn) & 0xFFFF, "<H")
            self.box = None
            ended = self.call(0x473E70)
            assert bool(ended) == (self.box in ("end", "end2020")), (turn, self.box, ended)
            if self.box:
                seen.setdefault(self.box, turn)
            if ended:
                assert self.r(REASON) == 5 and self.r(FLAGS, "<H") == flags | 2
                return seen, turn
        return seen, -1

    def launch(self, turn, word):
        self.reset()
        self.w(TURN, turn, "<h")
        self.w(LAUNCH, word, "<h")
        self.fragment(0x551EF5, 0x551F10)
        return self.r(LAUNCH, "<h")


def played(o, case):
    after = o.load(case)
    after["briefing"] = o.briefing()
    seen, end = o.rounds()
    after["warn"], after["end"] = seen.get("warn", -1), end
    after["by"] = "limit" if "end" in seen else "2020" if "end2020" in seen else "nothing"
    return after


def installed(home):
    """The words of every installed file, framed as docs/evidence/README.md has it."""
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
        tile = 14 if version == 0x33 else 13
        cities = at + 16 + (tile * head[2] + 2) * (head[7] + 1) + 2 * head[5] * head[6] + 10240 + 40 * g("<H", 698)
        leaders = 1 if data[678] == 0 else data[687].bit_count()
        at = cities + 92 * g("<H", 700) + 1453 + 60 * leaders
        block = data[at:at + 100] if flags & 0xC0 else b""
        yield path.relative_to(home).as_posix(), version, {
            "flags": flags, "turn": g("<h", 668), "year": g("<h", 670), "launch": g("<h", 672),
            "difficulty": data[684], "block": block}


def synthetic(rng):
    # Launch turns are rare in the files, so most cases have one far from the limit: they must not be mixed up.
    increment, start = rng.choice((0, 1, -1, 5, -5, 10, -12)), rng.choice((0, -4000, -1404, 1, 1900, 1950, 5160))
    limit = rng.choice((0, 1, 5, 6, rng.randrange(1, 650), rng.randrange(1, 650), rng.randrange(1, 650), -1, 32767))
    block = bytearray(rng.randbytes(100))
    struct.pack_into("<hhh", block, 84, increment, start, limit)
    return {"flags": rng.choice((0, 4, 8, 0x10, 0x40, 0x50, 0x80, 0x80, 0x90, 0xC0, 0xD0, 0x84, 0x88)),
            "turn": rng.randrange(0, 40), "year": rng.randrange(-4000, 6000), "difficulty": rng.randrange(6),
            "launch": rng.choice((-1, -1, -1, rng.randrange(700), limit)), "block": bytes(block)}


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=1500)
    p.add_argument("--seed", type=int, default=875)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    p.add_argument("--files", type=Path)
    a = p.parse_args()
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    o, files = Original(binary), {}
    for name, version, case in installed(home):
        after = played(o, case)
        files[name] = {"version": hex(version), "flags": hex(case["flags"]), "at_672": case["launch"],
                       "at_88": struct.unpack_from("<h", case["block"], 88)[0] if case["block"] else None, **after,
                       "flags_in_play": hex(after.pop("flags"))}
        files[name].pop("launch")
    rng, lines, tally = random.Random(a.seed), [], {}
    for _ in range(a.count):
        case = synthetic(rng)
        after = played(o, case)
        scenario = bool(case["flags"] & 0xC0)
        increment, start, limit = struct.unpack_from("<hhh", case["block"], 84)
        assert after["limit"] == (limit if scenario else 0) and after["launch"] == case["launch"], (case, after)
        if after["by"] == "limit":
            assert scenario and after["end"] == limit, (case, after)
        key = ("scenario, " if scenario else "ordinary, ") + "ended by " + after["by"]
        tally[key] = tally.get(key, 0) + 1
        lines.append(" ".join(map(str, (case["flags"], case["difficulty"], case["launch"], increment, start, limit, "->",
                                        after["flags"], after["limit"], after["briefing"], after["warn"], after["end"], after["by"]))))
    launches = 0
    for _ in range(500):
        turn, word = rng.randrange(700), rng.choice((-1, -5, 0, rng.randrange(700)))
        assert o.launch(turn, word) == (turn if word < 0 else word), (turn, word)
        launches += 1
    text = ("# flags difficulty launch_turn increment start maximum_turns -> flags in play, limit in play, number in the briefing, "
            "turn of the warning, turn the game ends, by what\n" + "\n".join(lines) + "\n")
    report = {"probe": "tools/scenario_deadline_check.py", "source": "civ2.bak, Test of Time 1.1, unpatched",
              "source_sha256": hashlib.sha256(binary).hexdigest(), "evidence": "native probe",
              "declaration": " ".join(__doc__.split("  CIVTOT_HOME")[0].split()), "contexts": len(lines), "seed": a.seed, "tally": tally,
              "launch_contexts": launches,
              "words": {"0x60764c": "file @672, every file: the turn of the first spaceship launch, -1 before it",
                        "0x5f5ea8": "scenario parameters @88, files with flag 0x40 or 0x80: Maximum Turns, 0 for none"},
              "static": ["0x60764c is set to -1 by the new-game routines (0x4162cc, 0x436470, 0x48c2c6, 0x4f76ae), written by the launch "
                         "0x551eb9 and by the network (0x41e051), and read by the year routine 0x46da89 alone",
                         "0x5f5ea8 is cleared by 0x46d730, read with the file's parameters (0x461b86), changed by the scenario editor "
                         "(0x522964), and read by four briefings (0x4183e8, 0x41caad, 0x4377f4, 0x4fadc2) and the date test 0x473e70",
                         "0x4743e0 asks the date test after the round close 0x4702fc has counted the turn up: turn 0x5f5ea8 is never played"],
              "files": files, "version_0x33": "civ2.bak does not read these; its fragments ran on the block of the same place",
              "not_tested": ["a running game", "the objective tally that follows an end"],
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.files:
        a.files.write_text("# limit in play, number in the briefing, turn the game ends, file\n" + "".join(
            f"{v['limit']} {v['briefing']} {v['end']} {name}\n" for name, v in files.items()))
    if a.report:
        a.report.write_text(json.dumps(report, indent=1) + "\n")
    print(json.dumps({"tally": tally, "files": len(files)}, indent=1))


if __name__ == "__main__":
    main()
