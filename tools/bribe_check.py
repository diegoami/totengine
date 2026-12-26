#!/usr/bin/env python3
"""Bribing a unit (#883) and the trigger BRIBEUNIT (row 23), executed from the unpatched civ2.bak under Unicorn.

Each context calls 0x4a88c9(envoy, unit on the tile, briber), as the move routine 0x54c69b does (call 0x54d115) when a unit of role 6
steps onto units of another civ outside a city. Out come the box shown (its name is put together by the program), what it names as the price,
both treasuries, the unit's whole record, both civs' counts of the type, the briber's word +0x1c, the civ whose tile it becomes, the
events of a file read by the original's own parser 0x4d3e44 that ran, and the answer to the move routine.

Run unchanged: 0x4a88c9, the bribe 0x4a7eb3, the stack count 0x56b64b, the palace distance 0x4a4d03, the nearest city 0x42fffc, the hit points
0x568d3e and 0x568d14, the note that a civ has noticed a unit 0x56ae5b, the evaluator 0x574aeb with its @AND gate, the dispatcher. Replaced: the
boxes (the case answers), sound, redrawing and animation, whether a civ knows the Diplomat's advance (0x49c820, from the case), the tile claim
0x57145c and the Spy's escape 0x4a46c6 (recorded; each has a probe of its own). The vectors hold numbers and texts written by this file only.

  CIVTOT_HOME=... python3 tools/bribe_check.py --report docs/evidence/bribe.json --vectors docs/evidence/bribe-vectors.txt
"""
import argparse
import hashlib
import json
import os
import random
import struct
from pathlib import Path

import event_words_check as words
from event_words_check import NAMES, events

TILE, HUMANS, LOCAL, ON = 0x4A88C9, 0x60765B, 0x67A6E0, 0x5D0A0C
CIV, STRIDE, CITIES, CITY_COUNT, UNITS = 0x5F68A8, 3348, 0x5FD150, 0x607668, 0x607C58
TYPES, FLAGS, MAP, WIDTH, HEIGHT, BATTLE = 0x5F4700, 0x607638, 0x6762F8, 0x6705A0, 0x6705A2, 0x6031B8
CIVS = NAMES["civ"]
ADVANCE = 5                                   # what the Diplomat, type 46, needs
W, H = 40, 40
# Types 0..47 of the vectors: cost, role, hit points (tens), minimum bribe. The costs are signed bytes, as the program keeps them.
_rng = random.Random(883)
KINDS = [(_rng.choice((1, 2, 3, 4, 5, 8, 12, 16, 60)), _rng.choice((0, 0, 1, 1, 2, 3, 4, 5, 5, 6, 7)), _rng.choice((1, 1, 2, 3)),
          _rng.choice((0, 0, 0, 0, -1, 50, 400, 2000))) for _ in range(48)]
KINDS[46], KINDS[47] = (3, 6, 1, 0), (3, 6, 1, 0)
SILENT = (0x40CEF0, 0x40CFC0, 0x41F4B8, 0x45A4B0, 0x40D7E7, 0x467D19, 0x45A815, 0x5400A0, 0x532E2A)


class Original(words.Original):
    def __init__(self, binary):
        super().__init__(binary)
        for address in SILENT:
            self.hook(address, lambda *_: self.back(0))
        self.hook(0x4094D0, lambda *_: (setattr(self, "name", ""), self.back(0)))
        self.hook(0x4094F0, lambda *_: (setattr(self, "name", self.name + self.text(self.args(1)[0])), self.back(0)))
        self.hook(0x41B080, lambda *_: (self.shown.append(self.args(2)[1]), self.back(0)))
        self.hook(0x436000, lambda *_: self.box(self.args(1)[0]))
        self.hook(0x40CF90, lambda *_: self.box(self.args(1)[0]))
        self.hook(0x4A9A90, lambda *_: (self.boxes.append(self.text(self.args(1)[0])), self.back(self.menu)))
        self.hook(0x57145C, lambda *_: (self.claims.append(self.args(4)), self.back(0)))
        self.hook(0x4A46C6, lambda *_: (self.escapes.append(self.args(3)), self.back(0)))
        self.cpu.ctl_flush_tb()

    def text(self, at):
        return bytes(self.cpu.mem_read(at, 32)).split(b"\0")[0].decode()

    def box(self, at):
        name = self.name if at == 0x62D3F0 else self.text(at)
        self.boxes.append(name)
        self.back(self.answer if name == "DESERT2" else 0)


def the_case(rng):
    a, d = rng.randrange(1, 8), rng.randrange(8)
    while d == a:
        d = rng.randrange(8)
    person = rng.random() < 0.5
    t = rng.randrange(48)
    if KINDS[t][3] == -1 and rng.random() < 0.7:
        t = 0
    x = rng.randrange(6, W - 6)
    y = rng.randrange(6, H - 6)
    y += (x + y) & 1
    cities = []
    for _ in range(rng.randrange(6)):
        cx = (x + rng.randrange(-12, 13)) % W if rng.random() < 0.7 else rng.randrange(W)
        cy = min(max(y + rng.randrange(-12, 13), 0), H - 1)
        cy ^= (cx + cy) & 1
        if (cx, cy) != (x, y) and all(c[:2] != (cx, cy) for c in cities):
            cities.append((cx, cy, rng.choice((a, a, d, d, rng.randrange(8))), rng.choice((0, 1, 1)), int(rng.random() < 0.9)))
    blocks = []
    for number in range(rng.randint(1, 3)):
        lines = [f"who={rng.choice((CIVS[a], CIVS[a], 'ANYBODY', 'ANYBODY', CIVS[rng.randrange(8)]))}",
                 f"whom={rng.choice((CIVS[d], CIVS[d], 'ANYBODY', 'ANYBODY', CIVS[rng.randrange(8)]))}", f"unittype={rng.choice((t, t, t, rng.randrange(48)))}"]
        rng.shuffle(lines)
        actions = events.money(1 << number, rng.choice(("TriggerAttacker", "TriggerDefender", "TriggerReceiver")))
        blocks.append(events.event([["BRIBEUNIT", *lines]], (["JUSTONCE"] if rng.random() < 0.3 else []) + actions))
    gold = [rng.choice((0, 50, 300, 1000, 5000, 20000, 30000)) for _ in range(2)]
    if rng.random() < 0.05:
        gold[1] = -rng.randrange(700, 3000)
    if rng.random() < 0.35:                   # about what it costs
        gold[0] = rng.randrange(20, 1500)
    return {"text": "\n".join(blocks), "a": a, "d": d, "person": person, "type": t, "envoy": rng.choice((46, 47)), "at": (x, y), "cities": cities,
            "stack": rng.choice((1, 1, 1, 1, 1, 2, 3)), "gold": gold, "governments": (rng.choice((1, 2, 3, 3, 5, 6)), rng.choice((1, 2, 3, 3, 5, 5, 4, 6))),
            "knows": int(rng.random() < 0.8), "answer": int(rng.random() < 0.8), "menu": rng.choice((-1, 0, 0, 1, 1)), "flags": rng.choice((0, 0x10, 0x10)),
            "word": rng.choice((0, 3, 9)), "damage": rng.choice((0, 0, 3, 9, 15)), "alive": rng.choice((0xFF, 0xFF, 0xFF, 0xFF & ~(1 << d)))}


def run(o, case):
    assert o.parse(case["text"]), case["text"]
    a, d, (x, y), t = case["a"], case["d"], case["at"], case["type"]
    o.boxes, o.shown, o.claims, o.escapes, o.name, o.log = [], [], [], [], "", []
    o.answer, o.menu, o.knowing = case["answer"], case["menu"], case["knows"] << a
    for i, (cost, role, hits, least) in enumerate(KINDS):
        row = TYPES + 40 * i
        o.w(row + 16, cost, "<b")
        o.w(row + 14, hits * 10, "<B")
        o.w(row + 18, role, "<b")
        o.w(row + 19, ADVANCE, "<b")
        o.w(row + 24, least)
    for address, value, kind in ((ON, 1, "<i"), (LOCAL, a if case["person"] else (a % 7) + 1, "<i"), (HUMANS, 1 << a if case["person"] else 0, "<B"),
                                 (events.ALIVE, case["alive"], "<B"), (FLAGS, case["flags"], "<H"), (MAP, 0, "<i"), (WIDTH, W, "<h"), (HEIGHT, H, "<h"),
                                 (BATTLE, 0, "<h"), (CITY_COUNT, len(case["cities"]), "<h"), (0x607666, 5, "<h")):
        o.w(address, value, kind)
    for i, (cx, cy, owner, palace, live) in enumerate(case["cities"]):
        raw = bytearray(92)
        struct.pack_into("<hh", raw, 0, cx, cy)
        raw[10], raw[11], raw[54] = owner, 5, palace << 1
        struct.pack_into("<I", raw, 86, 500 + i if live else 0)
        o.cpu.mem_write(CITIES + 92 * i, bytes(raw))
    for civ, gold, government in zip((a, d), case["gold"], case["governments"]):
        o.w(CIV + STRIDE * civ + 2, gold)
        o.w(CIV + STRIDE * civ + 0x15, government, "<B")
        o.w(CIV + STRIDE * civ + 0x1C, case["word"], "<h")
        o.w(CIV + STRIDE * civ + 0xD8 + t, 4, "<B")
    for slot in range(1 + case["stack"]):
        raw = bytearray(40)
        place, kind, owner = ((x - 2, y), case["envoy"], a) if slot == 0 else ((x, y), t if slot == 1 else 3, d)
        struct.pack_into("<hh", raw, 0, *place)
        raw[8], raw[9], raw[10], raw[11], raw[12] = kind, owner, 2, 0, case["damage"] if slot == 1 else 0
        raw[17], raw[18] = 2, 7               # fortified, at home in city 7
        struct.pack_into("<hh", raw, 26, slot - 1 if slot > 1 else -1, slot + 1 if 0 < slot < case["stack"] else -1)
        struct.pack_into("<I", raw, 30, 900 + slot)
        o.cpu.mem_write(UNITS + 40 * slot, bytes(raw))
    before = bytes(o.cpu.mem_read(UNITS + 40, 40))
    ended = o.call(TILE, 0, 1, a)
    after = bytes(o.cpu.mem_read(UNITS + 40, 40))
    changed = {i for i in range(40) if before[i] != after[i]}
    assert changed <= {9, 10, 11, 12, 17, 18}, changed
    counts = [o.r(CIV + STRIDE * c + 0xD8 + t, "<B") for c in (a, d)]
    assert counts == ([5, 3] if after[9] == a else [4, 4]) and all(c == (x, y, a, 1) for c in o.claims) and len(o.claims) == (after[9] == a)
    assert all(e == (0, 0, -1) for e in o.escapes) and len(o.escapes) == ended and o.r(CIV + STRIDE * d + 0x1C, "<h") == case["word"]
    return {"boxes": o.boxes, "shown": o.shown, "gold": [o.r(CIV + STRIDE * c + 2) for c in (a, d)], "word": o.r(CIV + STRIDE * a + 0x1C, "<h"),
            "unit": [after[i] for i in (9, 10, 11, 12, 17, 18)], "ran": [i for i, *_ in o.log], "ended": ended}


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=2500)
    p.add_argument("--seed", type=int, default=883)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, rng, lines = Original(binary), random.Random(a.seed), []
    text = lambda row: ",".join(map(str, row)) or "-"
    tally = {}
    for _ in range(a.count):
        case = the_case(rng)
        if rng.random() < 0.15:               # exactly what it takes, or one less
            told = run(o, {**case, "person": True, "answer": 0, "menu": 0})["shown"]
            if told:
                case["gold"] = [told[0] * (1 if case["person"] else 2) - rng.randrange(2), case["gold"][1]]
        got = run(o, case)
        who = "a person" if case["person"] else "a computer civ"
        what = "sabotages" if got["ended"] else "bribes" if got["unit"][0] == case["a"] else "does not"
        for key in (f"{who} {what}", *(f"box {b}" for b in got["boxes"]), *(["an event ran"] if got["ran"] else [])):
            tally[key] = tally.get(key, 0) + 1
        cities = "+".join(text(c) for c in case["cities"]) or "-"
        lines.append("\t".join((json.dumps(case["text"]), text((case["a"], case["d"], int(case["person"]), case["type"], case["envoy"], *case["at"], case["stack"])),
                                cities, text((*case["gold"], *case["governments"], case["knows"], case["answer"], case["menu"], case["flags"], case["word"],
                                              case["damage"], case["alive"])),
                                text(got["boxes"]), text(got["shown"]), text(got["gold"]), str(got["word"]), text(got["unit"]), text(got["ran"]), str(got["ended"]))))
    body = ("# types " + " ".join(text(k) for k in KINDS) + "\n# event text (JSON)\tbriber,owner,briber is a person,unit type,envoy type,x,y,units on the tile\t"
            "cities x,y,owner,palace,live\tgold of the two,governments of the two,briber knows the Diplomat's advance,answer to DESERT2,answer to "
            "SABOTAGEOPTIONS,game flags,word +0x1c,damage,living civs\tboxes\tprice shown\tgold after\tword after\tunit after: owner,movement spent,noticed "
            "by,damage,orders,home\tevents that ran\tanswer\n" + "\n".join(lines) + "\n")
    report = {"probe": "tools/bribe_check.py", "source": "civ2.bak, Test of Time 1.1, unpatched", "source_sha256": hashlib.sha256(binary).hexdigest(),
              "evidence": "native probe", "declaration": " ".join(__doc__.split("  CIVTOT_HOME")[0].split()), "contexts": len(lines), "seed": a.seed,
              "tally": dict(sorted(tally.items())),
              "static": ["0x54d115 is the only call in a game that is not over a network; 0 lets the step go on (0x54d12f), 1 ends it",
                         "the step onto a unit not bribed ends for role 6 at 0x54d5ed: orders cleared, no movement spent, no battle, no treaty broken",
                         "0x4a7f30: while the battle word 0x6031b8 is set a person's bribe goes by the computer's rule"],
              "not_tested": ["a running game", "network games", "a person whose turn is not on the screen", "several maps"],
              "vectors_sha256": hashlib.sha256(body.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(body)
    if a.report:
        a.report.write_text(json.dumps(report, indent=1) + "\n")
    print(json.dumps(report["tally"], indent=1))


if __name__ == "__main__":
    main()
