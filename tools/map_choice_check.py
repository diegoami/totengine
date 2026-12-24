#!/usr/bin/env python3
"""Original choice of map 0x573e89(unit, x, y, map) (#22, #183), executed whole from the unpatched
civ2.bak under Unicorn: to which map does a unit cross that uses its "native transport" ability?

Run unchanged: the routine, the maps its links reach 0x572f47(unit, 2), the maps open to it at its own
x, y 0x573218, and their tile readers 0x5700ff, 0x57054f, 0x57042e, 0x570f15, 0x570169, 0x56fff0.
Replaced: the menu object (0x557b4b, 0x40cf20, 0x559254 add an entry, 0x558d3b grey it, 0x558ef9 choose
one beforehand, 0x409580 show and wait, 0x557d6b, 0x557623, 0x55822a), the text lookup 0x486659 (its
answer is an input) and 0x4866dc. What the menu is given is recorded; what the player picks is an input.
The arguments x, y and map are not read by the routine: the probe passes nonsense there.
The current map's tiles sit behind 0x5deaa8, and its slot in the table 0x6762e8 holds other data, as a
trap. The vectors hold synthetic numbers only.

  CIVTOT_HOME=... python3 tools/map_choice_check.py --report docs/evidence/map-choice.json \\
      --vectors docs/evidence/map-choice-vectors.txt
"""
import argparse
import hashlib
import json
import os
import random
import struct
from pathlib import Path

import map_transit_check as mt

ROUTINE = 0x573E89
HUMANS, TURN, LAST_MAP = 0x60765B, 0x607648, 0x6705AE
MENU = {0x557B4B: 4, 0x40CF20: 8, 0x559254: 12, 0x558D3B: 8, 0x558EF9: 4, 0x409580: 4,
        0x557D6B: 0, 0x557623: 0, 0x55822A: 0}
MARKS = {0x573F30: "human with a reachable map", 0x5740D1: "computer with several open maps",
         0x57337A: "a reachable map is closed"}


def random_case(rng):
    here = rng.randrange(4)
    last = rng.choice((3, 3, 3, 3, max(here, 1), max(here, 2)))
    links = []
    for _ in range(rng.choice((0, 1, 2, 3, 3, 4, 5, 6, 8, 16))):
        a, b = rng.randrange(4), rng.randrange(4)
        if rng.random() < 0.7:
            a, b = rng.choice(((here, b), (a, here)))
        links.append((rng.choice((-1,) + (a,) * 9), b, rng.randrange(256)))
    owner = rng.choice((0, 1, 2, 3, 7))
    sea = rng.random() < 0.5
    tiles = []
    for _ in range(4):
        flags = rng.choice((0, 0, 0, 0, 1, 2, 3, 0x42, 0x82, 0xC2, rng.randrange(256)))
        who = rng.choice((owner, owner, 15, rng.randrange(16)))
        terrain = rng.choice((10 if sea else rng.randrange(10),) * 3 + (rng.randrange(16),))
        tiles.append([terrain | rng.randrange(16) << 4, flags, rng.randrange(256), rng.randrange(256),
                      rng.randrange(256), who << 4 | rng.randrange(16)])
    at = (rng.randrange(mt.W), rng.randrange(mt.H))
    if rng.random() < 0.04:
        at = rng.choice(((-1, 2), (mt.W, 2), (3, -1), (3, mt.H)))
    others = rng.randrange(256) & ~(1 << owner)
    return {"map": here, "last": last, "at": at, "links": links, "owner": owner,
            "native": rng.choice((0, 1, 3, 5, 0x10, 0xFF, 0x7FFF, -1, -1, -1, -32768, rng.randrange(-32768, 32768))),
            "domain": rng.choice((0, 0, 1, 2, 2, 3, -1)), "tiles": tiles,
            "humans": others | (rng.random() < 0.5) << owner, "turn": rng.randrange(600),
            "slot": rng.randrange(40), "text": rng.random() < 0.95, "pick": rng.choice((-1, 0, 1, 2, 3)),
            "current": rng.randrange(4), "noise": rng.randrange(1 << 30)}


class Original(mt.Machine):
    def __init__(self, binary):
        super().__init__(binary)
        self.cpu.mem_map(0, 0x1000)         # fs:[0], the exception chain
        self.menu, self.seen, self.case = [], set(), None
        for address, pop in MENU.items():
            self.hook(address, self._menu(address, pop))
        self.hook(0x486659, lambda *_: self.back(0 if self.case["text"] else 1))
        self.hook(0x4866DC, lambda *_: self.back(0))
        for address, note in MARKS.items():
            self.hook(address, lambda *_, note=note: self.seen.add(note))

    def _menu(self, address, pop):
        def action(*_):
            a = self.args(3)
            answer = 0
            if address == 0x559254:
                self.menu.append([a[1], 1])
            elif address == 0x558D3B:
                assert a[1] == 1 and self.menu[-1][0] == a[0]
                self.menu[-1][1] = 0
            elif address == 0x558EF9:
                self.chosen = a[0]
            elif address == 0x409580:
                self.shown, answer = True, self.case["pick"]
            self.back(answer, pop)
        return action

    def run(self, case):
        self.reset()
        self.menu, self.seen, self.case, self.shown, self.chosen = [], set(), case, False, None
        noise = random.Random(case["noise"])
        self.w(mt.HEADER, mt.W, "<h")
        self.w(mt.HEADER + 2, mt.H, "<h")
        self.w(LAST_MAP, case["last"], "<h")
        size = mt.W // 2 * mt.H * 6
        x, y = case["at"]
        offset = (mt.W // 2 * y + (x >> 1)) * 6
        self.w(mt.CURRENT, case["current"])
        for m in range(4):
            data = bytearray(noise.randbytes(size))
            if mt.on_map(case):
                data[offset:offset + 6] = bytes(case["tiles"][m])
            place = mt.MAPS + 0x1000 * m
            self.cpu.mem_write(place, bytes(data))
            if m == case["current"]:
                self.w(mt.ACTIVE, place, "<I")
                place = mt.MAPS + 0x4000
                self.cpu.mem_write(place, noise.randbytes(size))
            self.w(mt.TABLE + 4 * m, place, "<I")
        if not mt.on_map(case):
            self.cpu.mem_write(mt.OFF_MAP, bytes(case["tiles"][0]))
        for i, link in enumerate(case["links"]):
            self.cpu.mem_write(mt.LINKS + 3 * i, struct.pack("<bbB", *link))
        self.w(mt.LINK_COUNT, len(case["links"]))
        kind = noise.randrange(1, 80)
        base = mt.TYPES + 40 * kind
        self.cpu.mem_write(base, noise.randbytes(40))
        self.w(base + 0x22, case["native"], "<h")
        self.w(base + 9, case["domain"], "<b")
        self.w(HUMANS, case["humans"], "<B")
        self.w(TURN, case["turn"], "<h")
        unit = mt.UNITS + 40 * case["slot"]
        self.cpu.mem_write(unit, struct.pack("<hhh", x, y, case["map"]))
        self.w(unit + 8, kind, "<B")
        self.w(unit + 9, case["owner"], "<b")
        answer = self.call(ROUTINE, case["slot"], *(noise.randrange(-9, 99) for _ in range(3)))
        assert self.chosen is None or self.shown
        return answer


def encode(case, o, answer):
    tiles = case["tiles"] if mt.on_map(case) else [case["tiles"][0]] * 4
    return " ".join([
        str(case["map"]), str(case["last"] + 1), str(int(mt.on_map(case))),
        ":".join(str(v) for v in (case["native"], case["domain"], case["owner"], case["humans"], case["turn"],
                                  case["slot"], int(case["text"]), case["pick"])),
        ",".join(f"{a}:{b}" for a, b, _ in case["links"]) or "-",
        ",".join(bytes(r).hex() for r in tiles),
        ",".join(f"{m}:{live}" for m, live in o.menu) or "-",
        "-" if not o.shown else "none" if o.chosen is None else str(o.chosen), str(answer)])


HEADER_TEXT = ("# map maps on-map native:domain:owner:humans:turn:slot:text-found:pick links(a:b) tile-on-maps-0..3 "
               "menu-entries(map:selectable) entry-chosen-beforehand(- menu not shown) answer\n")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=2000)
    p.add_argument("--seed", type=int, default=573)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, rng = Original(binary), random.Random(a.seed)
    lines, marks = [], {note: 0 for note in MARKS.values()}
    kinds = dict.fromkeys(("human", "menu shown", "menu with no selectable entry", "one entry, no menu",
                           "menu closed without a choice", "menu text missing", "off the map", "fewer than four maps",
                           "no map", "a map"), 0)
    for _ in range(a.count):
        case = random_case(rng)
        answer = o.run(case)
        for note in o.seen:
            marks[note] += 1
        kinds["human"] += case["humans"] >> case["owner"] & 1
        kinds["menu shown"] += o.shown
        kinds["menu with no selectable entry"] += o.shown and o.chosen is None
        kinds["one entry, no menu"] += len(o.menu) == 1
        kinds["menu closed without a choice"] += o.shown and answer == -1
        kinds["menu text missing"] += not case["text"]
        kinds["off the map"] += not mt.on_map(case)
        kinds["fewer than four maps"] += case["last"] < 3
        kinds["no map" if answer == -1 else "a map"] += 1
        lines.append(encode(case, o, answer))
    text = HEADER_TEXT + "\n".join(lines) + "\n"
    report = {"probe": "tools/map_choice_check.py", "source": "civ2.bak, Test of Time 1.1, unpatched",
              "source_sha256": hashlib.sha256(binary).hexdigest(), "routine": hex(ROUTINE),
              "evidence": "native probe", "contexts": a.count, "seed": a.seed, "outcomes": kinds,
              "contexts_reaching": marks,
              "replaced": [f"{address:#x} (menu object)" for address in MENU] + ["0x486659 (text lookup, answer supplied)",
                                                                              "0x4866dc"],
              "supplied": ["link table and count", "four maps' tiles", "one unit and its type", "humans, turn", "the pick"],
              "not_reached": ["a negative turn", "more than 16 links (the loader stops there)", "a map word outside 0..3"],
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({"outcomes": kinds, "reaching": marks}, indent=1))


if __name__ == "__main__":
    main()
