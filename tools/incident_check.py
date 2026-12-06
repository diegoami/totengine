#!/usr/bin/env python3
"""The original's diplomatic-incident check (#564, eighth slice).

Executes the unpatched civ2.bak routine 0x53aede(a, b, mask) and the senate
test 0x5250c8(a, b) it calls, under Unicorn on synthetic contexts, on the
harness of tools/sea_transport_check.py. The routine is asked by every act of
war the original lets a civ `a` commit against a civ `b` (a Paradrop on a
city, a move or attack on a unit or city, Go To); every caller passes mask
0xE. It answers 1 when the act must not go on and 0 when it may, and shows
dialogs on the way:

* `a` at war with `b` (diplomacy byte +1 of the pair & 0x20), no treaty bit of
  the mask in the word, or `b` dead (alive mask 0x60765a): nothing is asked, 0;
* an alliance (word & 8): ANNOYALLIED is shown and the act is refused, 1;
* otherwise ANNOYPEACE (word & 4), ANNOYVASSAL (cease-fire with the vassal
  bit 0x40000) or ANNOYCEASE (word & 2), or ANNOY (a bit of the mask that is
  none of these) asks whether to go on; any answer but 1 refuses, 1;
* when going on, the senate 0x5250c8: a government below Republic (5) has
  none; the scenario flags (0x607640 & 0x80 with 0x5f5e50 & 1) switch it off;
  otherwise a threshold is 25 if `b`'s word towards `a` has bit 0x1000, 50 if
  `a` owns an active United Nations (wonder 24), then plus 15 per point of
  `b`'s reputation (byte +38), clamped to 0..75; `a`'s byte +30 (a per-turn
  rand() % 100 roll, written by 0x529453..0x5294e7) below the threshold
  lets the act go on; otherwise a Democracy (6) always overrules and a
  Republic (5) overrules when the civ's flag word has bit 4. An overrule shows
  OVERRULE and answers 1;
* with no overrule, a government of Republic or more shows ALLOWUN when `b`
  owns an active United Nations, else ALLOWAGGRESSOR when `b`'s word towards
  `a` has bit 0x1000 or `b`'s reputation is not 0, else ALLOWHAWKS, and
  answers 0. A lesser government shows nothing and answers 0.

The check writes no state: its effects (the loss of reputation, MAKEAGGRESSION
0x53ac50 and the broken treaties) are the capture routine's and the battle
routine's, not this one's. Original callees execute unchanged: the senate, the
wonder helpers 0x444a61/0x444a28/0x4449b0, the knowledge test 0x49c820 and the
clamp 0x566a30. Replaced callees (declared in the report): the message box
0x40cf90 (key recorded; the ANNOY* questions get the case's answer, the other
boxes 0), the name helpers 0x47a074/0x40cfc0 and the string slot 0x40cef0. The
vectors hold synthetic numbers only.
"""

import argparse
import hashlib
import json
import os
import random
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import sea_transport_check as sea  # noqa: E402

CHECK = 0x53AEDE
BLOCK, STRIDE = 0x5F68A0, 3348
SETTINGS, SCENARIO, ALIVE = 0x607640, 0x5F5E50, 0x60765A
WONDER_CITY, WONDER_OBSOLETE, CITY_OWNER = 0x607736, 0x5F5C18, 0x5FD15A
UN = 24
OBSOLETE_TECH = 12
STUBS = (0x40CEF0, 0x47A074, 0x40CFC0)
WAR, ALLIANCE, PEACE, CEASE, VASSAL, HOSTILE = 0x2000, 8, 4, 2, 0x40000, 0x1000


def civ_block(civ):
    return BLOCK + civ * STRIDE


class Original(sea.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.answer = 0
        for address in STUBS:
            self.cpu.hook_add(UC_HOOK_CODE, self._stub(0), begin=address, end=address)

    def _popup(self, cpu, _address, _size, _):
        key = struct.unpack("<I", cpu.mem_read(cpu.reg_read(self.sp) + 4, 4))[0]
        name = bytes(cpu.mem_read(key, 32)).split(b"\0")[0].decode("latin1")
        answer = self.answer if name.startswith("ANNOY") else 0
        self.popups.append(f"{name}={answer}" if name.startswith("ANNOY") else name)
        self._return(cpu, answer)


def random_case(rng):
    a = rng.randrange(1, 8)
    b = rng.choice([c for c in range(1, 8) if c != a])
    word = rng.choice((0, CEASE, CEASE, CEASE, PEACE, PEACE, PEACE, PEACE, ALLIANCE,
                       CEASE | PEACE, PEACE | ALLIANCE, 0x10))
    if rng.random() < 0.1:
        word |= WAR
    if rng.random() < 0.25:
        word |= VASSAL
    if rng.random() < 0.3:
        word |= HOSTILE
    word |= rng.choice((0, 0, 1, 0x10, 0x20, 0x100, 0x20000, 0x80000))
    back = rng.choice((0, 0, HOSTILE, HOSTILE, 0x20, 0x2000))
    mask = 0xE if rng.random() < 0.85 else rng.choice((2, 4, 8, 6, 0x1000, 0x1010, 0x40000, 0xFFFF))
    alive = rng.randrange(256) | 1
    alive = alive | (1 << b) if rng.random() < 0.9 else alive & ~(1 << b)
    government = rng.choice((0, 1, 4, 5, 5, 5, 5, 6, 6, 6))
    reputation = rng.choice((0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 9, 200))
    threshold = 25 * bool(back & HOSTILE)
    wonder = rng.choice(("none", "none", "a", "b", "b", "c"))
    if wonder == "a":
        threshold = 50
    threshold = max(0, min(75, threshold + 15 * reputation))
    roll = rng.choice((0, 99, 24, 25, 26, 49, 50, 51, 74, 75, 76,
                       max(0, threshold - 1), threshold, min(99, threshold + 1),
                       rng.randrange(100), rng.randrange(100), rng.randrange(256)))
    return {
        "a": a, "b": b, "mask": mask, "word": word, "back": back, "alive": alive,
        "government": government, "reputation": reputation, "roll": roll,
        "flags": rng.randrange(1 << 16), "settings": rng.choice((0, 0, 0x80, 0x80, 0x1F)),
        "scenario": rng.choice((0, 0, 1, 0x10, 0x11, 0xFFFF)),
        "wonder": wonder, "obsolete": rng.random() < 0.2, "answer": int(rng.random() < 0.7),
        "third": rng.choice([c for c in range(1, 8) if c not in (a, b)]),
    }


def setup(o, case):
    o.reset()
    for civ in range(8):
        o.cpu.mem_write(civ_block(civ), bytes(STRIDE))
    a, b = case["a"], case["b"]
    o.w(civ_block(a), case["flags"], "<H")
    o.w(civ_block(a) + 29, case["government"], "<B")
    o.w(civ_block(a) + 30, case["roll"], "<B")
    o.w(civ_block(a) + 40 + 4 * b, case["word"], "<I")
    o.w(civ_block(b) + 38, case["reputation"], "<B")
    o.w(civ_block(b) + 40 + 4 * a, case["back"], "<I")
    o.w(ALIVE, case["alive"], "<B")
    o.w(SETTINGS, case["settings"], "<H")
    o.w(SCENARIO, case["scenario"], "<H")
    # Wonder 24 (the United Nations) in city slot 5 of its owner, or in none.
    owner = {"a": a, "b": b, "c": case["third"]}.get(case["wonder"])
    for wonder in range(28):
        o.w(WONDER_CITY + 2 * wonder, -1, "<h")
        o.w(WONDER_OBSOLETE + wonder, -2, "<b")
    if owner is not None:
        o.w(WONDER_CITY + 2 * UN, 5, "<h")
        o.w(CITY_OWNER + 5 * 92, owner, "<B")
    if case["obsolete"]:
        o.w(WONDER_OBSOLETE + UN, OBSOLETE_TECH, "<b")
        known = case["third"]
        o.w(civ_block(known) + 0x60 + OBSOLETE_TECH // 8, 1 << (OBSOLETE_TECH % 8), "<B")
    o.answer = case["answer"]


def run_case(o, case):
    setup(o, case)
    result = o.call(CHECK, case["a"], case["b"], case["mask"])
    return encode(case, result, o.popups)


def encode(case, result, popups):
    return " ".join(map(str, [
        f"{case['a']},{case['b']},{case['mask']:#x}", f"{case['word']:#x}", f"{case['back']:#x}",
        f"{case['alive']:#x}", case["government"], case["reputation"], case["roll"],
        f"{case['flags']:#x}", f"{case['settings']:#x}", f"{case['scenario']:#x}",
        case["wonder"] + (":obsolete" if case["obsolete"] else ""), case["third"], case["answer"],
        "->", result, ("+".join(popups) or "-")]))


HEADER = (
    "# a,b,mask word_ab(a's diplomacy word of b) word_ba alive_mask government_a reputation_b "
    "roll_a(civ byte +30) flags_a(civ word +0) settings(0x607640) scenario(0x5f5e50) "
    "united_nations(none|a|b|c: the owner of its city; :obsolete = its advance known) third(civ c) "
    "answer(to ANNOY* questions) -> result(1 = refuse) dialogs(+ joined; ANNOY*=answer)\n")


def run(binary, count, seed=5650):
    o = Original(binary)
    rng = random.Random(seed)
    return [run_case(o, random_case(rng)) for _ in range(count)]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path, help="JSON summary")
    parser.add_argument("--vectors", type=Path, help="one case per line")
    parser.add_argument("--cases", type=int, default=3000, help="contexts")
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    lines = run(binary, args.cases)
    text = HEADER + "\n".join(lines) + "\n"
    tally = {}
    for line in lines:
        outcome = line.split(" -> ")[1] if " -> " in line else line.split("-> ")[1]
        key = outcome.split(" ")[1]
        for dialog in key.split("+"):
            tally[dialog.split("=")[0]] = tally.get(dialog.split("=")[0], 0) + 1
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routines": "0x53aede (incident check), 0x5250c8 (senate), 0x444a61/0x444a28/0x4449b0 "
                    "(active wonder), 0x49c820 (knowledge), 0x566a30 (clamp)",
        "replacement_callees": {
            "0x40cf90": "message box: key recorded; ANNOY* questions get the case's answer",
            "0x47a074, 0x40cfc0, 0x40cef0": "name helpers and string slot: return 0",
            "UI": "as tools/sea_transport_check.py",
        },
        "cases": len(lines),
        "dialogs": dict(sorted(tally.items())),
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
        "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({"cases": report["cases"], "dialogs": report["dialogs"],
                      "vectors_sha256": report["vectors_sha256"]}))


if __name__ == "__main__":
    main()
