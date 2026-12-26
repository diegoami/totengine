#!/usr/bin/env python3
"""A scenario's protagonist and its four objective thresholds (#888), executed from the unpatched civ2.bak under Unicorn.

The scenario parameters 0x5f5e50 end with five words: +90 the protagonist (0 for none) and +92, +94, +96, +98 the four
thresholds. Every context, of an installed file or synthetic, runs the original's own code in turn:

  4615b4..461650  the loader settles the scenario flags of 0x607640
  461b5e..461bc5  the loader reads the 100 bytes of parameters, or clears them (0x46d730)
  486a80          the score of a civ, whole, for the civs 0..7: which of the five verdicts it takes

Run unchanged: those fragments, the score and all it calls (the objectives of a city 0x42fe1c, the spaceship 0x5519b3, the
clamp 0x566a30), and 0x46d730 but for its file helpers 0x5b1920 and 0x5b1950. Replaced: the reader 0x5b3810 (the bytes of
the case). The verdict is read where the score has settled it (0x4870e1). The report names files and numbers, the vectors hold
numbers only.

  CIVTOT_HOME=... python3 tools/scenario_objectives_check.py --report docs/evidence/scenario-objectives.json \\
      --vectors docs/evidence/scenario-objectives-vectors.txt --files docs/evidence/scenario-objectives-files.txt
"""
import argparse
import hashlib
import json
import os
import random
import struct
from pathlib import Path

from map_transit_check import STACK, Machine

FLAGS, TURN, YEAR, CITY_COUNT, CIVS_MASK = 0x607640, 0x607648, 0x60764A, 0x607668, 0x60765A
PARAMETERS, WONDERS, CITIES = 0x5F5E50, 0x607736, 0x5FD150
PROTAGONIST_TOTAL, OWN_TOTAL, POINTS = 0x628B84, 0x628BA8, 0x628B88
FRAME = 0x118000                # the loader's own frame, in a page of its own
VERDICTS = ("decisive victory", "marginal victory", "stalemate", "marginal defeat", "decisive defeat")
WORDS = ("option word", "protagonist", "decisive victory", "marginal victory", "marginal defeat", "decisive defeat")


class Original(Machine):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn.x86_const import UC_X86_REG_EBP
        self.bp = UC_X86_REG_EBP
        self.cpu.mem_map(0x110000, 0x10000)
        self.block, self.verdict = b"", None
        self.hook(0x5B3810, lambda *_: self.read())
        for address in (0x5B1920, 0x5B1950):
            self.hook(address, lambda *_: self.back(0))
        self.hook(0x4870E1, lambda *_: self.settled())
        self.cpu.ctl_flush_tb()

    def read(self):
        to, size, count, _ = self.args(4)
        assert (to, size, count) == (PARAMETERS, 100, 1), hex(to)
        self.cpu.mem_write(to, self.block)
        self.back(1)

    def settled(self):
        self.verdict = self.r(self.cpu.reg_read(self.bp) - 4)

    def fragment(self, start, stop):
        self.cpu.reg_write(self.sp, STACK)
        self.cpu.emu_start(start, stop, count=100_000)
        assert self.cpu.reg_read(self.ip) == stop, hex(self.cpu.reg_read(self.ip))

    def words(self):
        return [self.r(PARAMETERS, "<h")] + [self.r(PARAMETERS + at, "<h") for at in (90, 92, 94, 96, 98)]

    def load(self, case):
        """The loader's two fragments over a dirty block: the words as they stand when the game starts."""
        self.reset()
        self.block = case["block"]
        self.cpu.reg_write(self.bp, FRAME)
        self.cpu.mem_write(FRAME - 0x1A00, bytes(0x1A00))
        self.cpu.mem_write(PARAMETERS, b"\x5A" * 100)
        self.w(FLAGS, case["flags"], "<H")
        self.w(TURN, case["turn"], "<h")
        self.w(CIVS_MASK, 0xFF, "<B")               # everyone lives: no bonus for conquest
        self.fragment(0x4615B4, 0x461650)
        self.fragment(0x461B5E, 0x461BC5)
        self.w(CITY_COUNT, len(case["cities"]), "<h")
        for i, raw in enumerate(case["cities"]):
            self.cpu.mem_write(CITIES + 92 * i, raw)
        self.cpu.mem_write(WONDERS, struct.pack("<28h", *case["wonders"]))
        return self.r(FLAGS, "<H"), self.words()

    def verdicts(self):
        """Each civ's verdict; empty when the scenario is not decided by objectives."""
        out, totals = [], []
        for civ in range(8):
            self.verdict = None
            self.call(0x486A80, civ)
            if self.verdict is None:
                continue
            own = self.r(OWN_TOTAL)
            assert self.r(POINTS) == (1000, 750, 500, 250, 0)[self.verdict] + 10 * own, (civ, self.verdict, own)
            out.append(self.verdict)
            totals.append((own, self.r(PROTAGONIST_TOTAL)))
        assert len(out) in (0, 8)
        return out, totals


def city(owner, flags, number, rng):
    raw = bytearray(rng.randbytes(92))
    raw[9], raw[10] = flags, owner
    struct.pack_into("<I", raw, 86, number)
    return bytes(raw)


def expected(words, own):
    """What the static reading of 0x486fc5..0x4870e1 says, held against every run."""
    _, protagonist, decisive, marginal, lost, routed = words
    out = []
    for civ in range(8):
        total = own[civ] if not protagonist else own[protagonist] if 0 < protagonist < 8 else 0
        verdict = 0 if total >= decisive else 1 if total >= marginal else 4 if total <= routed else 3 if total <= lost else 2
        out.append(4 - verdict if protagonist and protagonist != civ else verdict)
    return out


def installed(home):
    """The words, cities and wonders of every installed file, framed as docs/evidence/README.md has it."""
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
        first = at + 16 + (tile * head[2] + 2) * (head[7] + 1) + 2 * head[5] * head[6] + 10240 + 40 * g("<H", 698)
        count = g("<H", 700)
        leaders = 1 if data[678] == 0 else data[687].bit_count()
        at = first + 92 * count + 1453 + 60 * leaders
        yield path.relative_to(home).as_posix(), version, {
            "flags": flags, "turn": g("<h", 668), "block": data[at:at + 100] if flags & 0xC0 else b"",
            "cities": [data[first + 92 * i:first + 92 * i + 92] for i in range(count)],
            "wonders": struct.unpack_from("<28h", data, 906)}


def synthetic(rng):
    option = rng.choice((2, 2, 2, 6, 6, 0, 4, 0x13, rng.randrange(0x8000)))
    protagonist = rng.choice((0, 0, 0, 1, 1, 2, 3, 7, rng.randrange(8), rng.randrange(8), rng.choice((8, 255, 264, -1, 0x100))))
    own = [rng.randrange(7) for _ in range(8)]
    middle = own[protagonist if 0 < protagonist < 8 else rng.randrange(8)]
    near = lambda: max(0, middle + rng.randrange(-2, 3))
    thresholds = rng.choice((
        sorted((near() for _ in range(4)), reverse=True), sorted((near() for _ in range(4)), reverse=True),
        [middle + 3, middle + 2, middle - 2, middle - 3], [near() for _ in range(4)],
        [rng.choice((0, 1, -1, 32767, -32768, middle)) for _ in range(4)]))
    block = bytearray(rng.randbytes(100))
    struct.pack_into("<h", block, 0, option)
    struct.pack_into("<5h", block, 90, protagonist, *thresholds)
    cities = [city(civ, rng.choice((4, 0x84, 0xFF)), 1, rng) for civ in range(8) for _ in range(own[civ])]
    cities += [city(rng.randrange(8), rng.choice((0, 0xFB, 2)), 1, rng) for _ in range(rng.randrange(6))]
    cities += [city(rng.randrange(8), 4, 0, rng) for _ in range(rng.randrange(3))]       # razed cities count for nobody
    rng.shuffle(cities)
    wonders = [rng.choice((-1, -2, rng.randrange(len(cities)) if cities else -1)) for _ in range(28)]
    return {"flags": rng.choice((0x80, 0x80, 0x80, 0x90, 0x50, 0xD0, 0x40, 0xC0, 0, 0x10, 0x08)), "turn": rng.randrange(40),
            "block": bytes(block), "cities": cities, "wonders": wonders}


def tally_of(case, option):
    own = [0] * 8
    for i, raw in enumerate(case["cities"]):
        if raw[86:90] != bytes(4) and raw[10] < 8:
            own[raw[10]] += (raw[9] >> 2 & 1) + (case["wonders"].count(i) if option & 4 else 0)
    return own


def played(o, case):
    flags, words = o.load(case)
    verdicts, totals = o.verdicts()
    own = tally_of(case, words[0])
    decided = bool(flags & 0x80 and words[0] & 2)
    assert bool(verdicts) == decided, (case["flags"], words)
    if decided:
        assert [t[0] for t in totals] == own, (totals, own)
        assert verdicts == expected(words, own), (verdicts, words, own)
        for civ, (_, side) in enumerate(totals):
            assert side == (own[words[1] or civ] if 0 <= words[1] < 8 else 0), (words, own, side)
    return flags, words, own, verdicts


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=1500)
    p.add_argument("--seed", type=int, default=888)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    p.add_argument("--files", type=Path)
    a = p.parse_args()
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    o, files = Original(binary), {}
    text = lambda values: ",".join(map(str, values))
    for name, version, case in installed(home):
        flags, words, own, verdicts = played(o, case)
        files[name] = {"version": hex(version), "flags": hex(case["flags"]), "scenario": bool(case["flags"] & 0xC0),
                       **dict(zip(WORDS, words)), "objectives of civs 0..7": own, "verdicts of civs 0..7": verdicts}
    rng, lines, tally = random.Random(a.seed), [], {}
    for _ in range(a.count):
        case = synthetic(rng)
        flags, words, own, verdicts = played(o, case)
        scenario = bool(case["flags"] & 0xC0)
        stored = [struct.unpack_from("<h", case["block"], at)[0] for at in (0, 90, 92, 94, 96, 98)]
        assert words == (stored if scenario else [0] * 6), (case["flags"], stored, words)
        kind = ("ordinary" if not scenario else "not by objectives" if not verdicts else
                "protagonist" if words[1] else "no protagonist")
        tally[kind] = tally.get(kind, 0) + 1
        for verdict in verdicts:
            key = f"{kind}, {VERDICTS[verdict]}"
            tally[key] = tally.get(key, 0) + 1
        lines.append(f"{case['flags']} {case['block'].hex()} -> {flags} {text(words)} {text(own)} {text(verdicts) or '-'}")
    body = ("# file flags, the 100 bytes of parameters -> flags in play; option word, protagonist, thresholds decisive victory, "
            "marginal victory, marginal defeat, decisive defeat in play; objectives of civs 0..7; verdicts of civs 0..7 (0 decisive "
            "victory, 1 marginal victory, 2 stalemate, 3 marginal defeat, 4 decisive defeat; - not decided by objectives)\n"
            + "\n".join(lines) + "\n")
    report = {"probe": "tools/scenario_objectives_check.py", "source": "civ2.bak, Test of Time 1.1, unpatched",
              "source_sha256": hashlib.sha256(binary).hexdigest(), "evidence": "native probe",
              "declaration": " ".join(__doc__.split("  CIVTOT_HOME")[0].split()), "contexts": len(lines), "seed": a.seed,
              "tally": dict(sorted(tally.items())),
              "words": {"0x5f5eaa": "+90 protagonist, 0 for none", "0x5f5eac": "+92 decisive victory at or above",
                        "0x5f5eae": "+94 marginal victory at or above", "0x5f5eb0": "+96 marginal defeat at or below",
                        "0x5f5eb2": "+98 decisive defeat at or below"},
              "order": "decisive victory, marginal victory, decisive defeat, marginal defeat, stalemate: the first that holds",
              "admission": "flag 0x80 and bit 2 of the option word +0; without either the score is the ordinary one",
              "sides": "the protagonist's objectives decide for everybody and every other civ takes the opposite verdict; "
                       "without a protagonist each civ is measured by its own objectives",
              "static": ["the score's callers 0x42b9aa, 0x42bf43 (score window) and 0x46fec2 (hall of fame) are not run",
                         "0x5222e4..0x522503 is the scenario editor's dialog, which writes the five words"],
              "files": files, "version_0x33": "civ2.bak does not read these; its fragments ran on the block of the same place",
              "not_tested": ["a running game", "the bonus for conquest, which doubles the points and leaves the verdict"],
              "vectors_sha256": hashlib.sha256(body.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(body)
    if a.files:
        a.files.write_text("# option word, protagonist, the four thresholds in play (- not a scenario); file\n" + "".join(
            f"{text(v[k] for k in WORDS) if v['scenario'] else '-'} {name}\n" for name, v in files.items()))
    if a.report:
        a.report.write_text(json.dumps(report, indent=1) + "\n")
    print(json.dumps({"tally": report["tally"], "files": len(files),
                      "fall": files.get("FallRome/ROMFALL.scn"), "save": files.get("Scenario/FallRome/429dec.sav")}, indent=1))


if __name__ == "__main__":
    main()
