#!/usr/bin/env python3
"""What the original makes of a saved game whose events have been taken out while Events.txt was exchanged. Native, civ2.bak under Unicorn.

Scenario authors change a scenario's events during the game so: the player saves, a program copies the next file over
Events.txt and removes the event block from the save, the player loads. Each context has two event files written here. The
first is read by the original's parser 0x4d3e44 and dirtied: events that have happened (0x20000000), flag words, a delay that
0x575fbb has put into the list. Then run, one after the other, the loader's look for the block (0x461d71, the file having no
more to give), the reading of the folder's file (0x4638e8) and the look for SCENARIOLOADED events (0x463fa7..0x463fbe).

Replaced: the C library's file calls, the heap, 0x567d2b (which file of several, here the one), 0x4ac0f5, 0x575bfe (the cities
that events watch), the window's text calls. A control gives the loader the block's mark; it goes on to read the block then.

  CIVTOT_HOME=... python3 tools/file_change_check.py --report docs/evidence/file-change.json --vectors docs/evidence/file-change-vectors.txt
"""
import argparse
import hashlib
import json
import os
import random
from collections import Counter
from pathlib import Path

import no_schism_check as events

ROUND, LOOK, NO_BLOCK, BLOCK, READ_FOLDER, ASK = 0x5D0A0C, 0x461D71, 0x4622EA, 0x461DBB, 0x4638E8, 0x4D3285
FREAD, COMPARE, EXISTS, STRCPY = 0x5B3810, 0x5B4110, 0x411F23, 0x5B1220
QUEUED = 0x100000


class Original(events.Original):
    def __init__(self, binary):
        super().__init__(binary)
        self.block = False
        self.hook(FREAD, lambda *_: self.back(int(self.block)))
        self.hook(COMPARE, lambda *_: self.back(0))
        self.hook(EXISTS, lambda *_: self.back(1))
        for address in (0x47D7AB, 0x47D570, 0x4AC0F5, 0x575BFE):
            self.hook(address, lambda *_: self.back(0))
        self.cpu.ctl_flush_tb()

    def queued(self):
        """The delay is put into the list by the original itself."""
        self.log[-1] = (self.log[-1][0], "queued")

    def listed(self):
        out, record = [], self.r(events.HEAD, "<I")
        while record:
            out.append(record)
            record = self.r(record + events.NEXT, "<I")
        return out

    def flags(self):
        """The flag words stand in the @INITFLAG record."""
        return next((r + 0x88 for r in self.listed() if self.r(r + 9, "<B") & 8), None)

    def state(self):
        records, flags = self.listed(), self.flags()
        return {"records": len(records), "happened": sum(bool(self.r(r + 4, "<I") & events.SPENT) for r in records),
                "waiting": sum(self.r(r, "<I") == QUEUED for r in records),
                "flags": [self.r(flags + 4 * c, "<I") for c in range(8)] if flags else None}

    def look(self, block):
        """The loader's look for the block: where it goes, and whether it says there are events."""
        from unicorn.x86_const import UC_X86_REG_EBP, UC_X86_REG_EIP, UC_X86_REG_ESP
        self.block = block
        self.w(ROUND, 1)
        saved = [self.cpu.reg_read(r) for r in (UC_X86_REG_EBP, UC_X86_REG_ESP)]
        self.cpu.reg_write(UC_X86_REG_EBP, saved[1] - 0x100)
        self.cpu.reg_write(UC_X86_REG_ESP, saved[1] - 0x2000)
        self.cpu.emu_start(LOOK, BLOCK if block else NO_BLOCK, count=2000)
        at = self.cpu.reg_read(UC_X86_REG_EIP)
        for register, value in zip((UC_X86_REG_EBP, UC_X86_REG_ESP), saved):
            self.cpu.reg_write(register, value)
        return at, self.r(ROUND, "<I")

    def run(self, old, new, happened, flags):
        assert self.parse(old), old
        self.log = []
        for record in self.records:                               # the delays queue themselves
            if self.r(record + 4, "<I") & 0x1000 or self.delayed(record):
                self.call(events.DISPATCH, record, this=events.EVENTS)
        for number in happened:
            at = self.records[number] + 4
            self.w(at, self.r(at, "<I") | events.SPENT, "<I")
        if self.flags():
            for civ, word in enumerate(flags):
                self.w(self.flags() + 4 * civ, word, "<I")
        before = self.state()
        assert self.look(True) == (BLOCK, 0)
        assert self.look(False) == (NO_BLOCK, 0)
        self.lines = new.split("\n")
        self.w(events.FILE, events.STREAM, "<I")
        self.call(READ_FOLDER)
        assert self.r(ROUND, "<I") == 1, "the folder's events were not taken"
        self.records, self.log = self.listed(), []
        after = self.state()
        self.call(ASK, this=events.EVENTS)
        return before, after, [n for n, what in self.log if what == "run"]

    def delayed(self, record):
        return self.r(record + 0xF6, "<h") > 0


def a_file(rng, base):
    blocks, triggers = [], []
    flagged = rng.random() < 0.6
    for number in range(rng.randint(2, 6)):
        loaded = rng.random() < 0.4
        trigger = ["SCENARIOLOADED"] if loaded else ["TURN", f"turn={rng.randint(1, 60)}"]
        actions = [*(["JUSTONCE"] if rng.random() < 0.5 else []), *(["DELAY", f"delay={rng.randint(1, 9)}"] if not loaded and rng.random() < 0.4 else []),
                   *events.money(base + number, events.CIVS[1])]
        blocks.append(events.event([trigger], actions))
        triggers.append(loaded)
    return ("@INITFLAG\n" if flagged else "") + "\n".join(blocks), triggers, flagged


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=600)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    args = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, rng, lines, seen = Original(binary), random.Random("file change"), [], Counter()
    for _ in range(args.count):
        (old, was, first), (new, now, second) = a_file(rng, 1), a_file(rng, 101)
        happened = [n + first for n in range(len(was)) if rng.random() < 0.5]
        flags = [rng.randrange(1, 1 << 16) for _ in range(8)]
        before, after, acted = o.run(old, new, happened, flags)
        assert before["happened"] >= len(happened) and (before["flags"] is None or before["flags"] == flags)
        assert after == {"records": len(now) + second, "happened": 0, "waiting": 0, "flags": [0] * 8 if second else None}, after
        acted = [n - second for n in acted]
        assert acted == [n for n, loaded in enumerate(now) if loaded]
        seen["contexts"] += 1
        seen["events that had happened"] += before["happened"]
        seen["delays that waited"] += before["waiting"]
        seen["contexts with flags set"] += first
        seen["SCENARIOLOADED events that act"] += len(acted)
        text = lambda t: t.replace("\n", "|")
        lines.append("\t".join((",".join(str(n - first) for n in happened) or "-", ",".join(map(str, flags)), text(old), text(new), ",".join(map(str, acted)) or "-")))
    body = ("# events-of-the-old-file-that-have-happened flags-of-civs-0..7 old new -> events of the new file that act at the load\n"
            "# Afterwards no event has happened, no delay waits and no flag is set. In a text | ends a line.\n" + "\n".join(lines) + "\n")
    report = {"source": "native probe", "binary_sha256": hashlib.sha256(binary).hexdigest(), "declaration": " ".join(__doc__.split()),
              "seen": dict(seen), "vectors_sha256": hashlib.sha256(body.encode()).hexdigest()}
    if args.vectors:
        args.vectors.write_text(body)
    if args.report:
        args.report.write_text(json.dumps(report, indent=1) + "\n")
    print(json.dumps(report["seen"], indent=1))


if __name__ == "__main__":
    main()
