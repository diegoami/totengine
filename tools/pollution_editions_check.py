#!/usr/bin/env python3
"""Pollution and global warming in both originals: Test of Time 1.1 and MGE 5.4.0f (W05, #792).

Runs the contexts of tools/pollution_check.py in civ2.bak and again in the MGE civ2.exe and
compares what each did. MGE has one map, so `update` contexts with more maps are left out. A
context that differs is run again in both without what the editions are known to treat apart:
impassable terrain (MGE has none) and tiles with both bits 0x82 (a transporter in ToT, a polluted
airbase or city in MGE). What still differs must contain a blast, whose fallout MGE draws for and
ToT does not. A difference is a finding about the editions; the engine follows ToT.

The MGE entry points come from the Cleanroom's W05 appendix; this probe's other MGE addresses are
operands and call targets read in the disassembly of those routines. Nothing is launched and no
file of either installation is written.

  CIVTOT_HOME=... CIVMGE_HOME=... python3 tools/pollution_editions_check.py \\
      --out-dir docs/evidence

Each case is stored in track P's format, so tools/edition_case_check.py must be there to write one.
"""

import argparse
import copy
import hashlib
import json
import os
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import pollution_check as p  # noqa: E402

# ToT address -> MGE address, `length` bytes from each.
RANGES = [(0x607638, 0x655AE8, 0x2C), (0x607666, 0x655B16, 4), (0x607736, 0x655BE6, 56), (0x6705A0, 0x6D1160, 6),
          (0x5DEAA8, 0x636598, 4), (0x5DEAD0, 0x6365C0, 32), (0x67A6E0, 0x6D1DA0, 4), (0x6031B8, 0x654FA8, 2),
          (0x5F5E50, 0x64BC60, 2), (p.SHIELDS, 0x6A65CC, 4), (p.INTENSITY, 0x6A6584, 4), (p.FACTOR, 0x6A65C4, 4),
          (p.DIVISOR, 0x6A65F8, 4), (p.RAND_STATE, 0x639E50, 4), (0x5D75A8, 0x62EDF8, 4), (0x5F5C18, 0x64BA28, 28)]
ENTRIES = {p.SHIELD: 0x4E9C14, p.CITY: 0x4EFD44, p.TALLY: 0x4E7641, p.UPDATE: 0x486C2E, p.TERRAIN: 0x4868FB,
           p.BLAST: 0x5B9179}
MGE_CITIES, MGE_CITY_SIZE = 0x64F340, 88
MGE_CIVS, MGE_CIV_SIZE = 0x64C698, 1428
# City record fields: ToT offset, MGE offset, length (ToT's map number at +4 has no MGE field).
CITY_FIELDS = ((0, 0, 4), (6, 4, 4), (0x0A, 8, 2), (0x36, 0x34, 5), (0x56, 0x54, 4))
CIV_FIELDS = ((24, 24, 1), (0x60, 0x60, 13))
NOWHERE = 0x2F0000  # writes to state MGE does not have


class Mge(p.Original):
    notes = {0x410402: ("CENTER", 2, 8), 0x4EB571: ("NOTICE", 2, 0), 0x4105F8: ("SHOW", 3, 0),
             0x57F657: ("BLAST", 2, 0), 0x4F3F30: ("CITYNOTICE", 2, 0), 0x410030: ("BOX", 1, 0),
             0x47CEA6: ("DRAW", 2, 0)}
    silent = {0x47CE1E: 0}
    waste, warming, skip = 0x4E989A, ENTRIES[p.TERRAIN], None
    window = (0x624000, 0xC0000)

    def __init__(self, binary):
        super().__init__(binary)
        self.cpu.mem_map(NOWHERE & ~0xFFFF, 0x10000)

    def at(self, address):
        if address < 0x400000:
            return address
        if address in ENTRIES:
            return ENTRIES[address]
        for tot, mge, length in RANGES:
            if tot <= address < tot + length:
                return mge + address - tot
        for start, size, count, to, to_size, fields in (
                (p.CITIES, 92, 64, MGE_CITIES, MGE_CITY_SIZE, CITY_FIELDS),
                (p.CIVS, p.CIV_SIZE, 8, MGE_CIVS, MGE_CIV_SIZE, CIV_FIELDS)):
            slot, offset = divmod(address - start, size)
            if 0 <= slot < count:
                for a, b, length in fields:
                    if a <= offset < a + length:
                        return to + to_size * slot + b + offset - a
        return NOWHERE

    def put(self, address, data):
        if address < 0x400000:
            return super().put(address, data)
        for i, byte in enumerate(data):  # a record's fields move one by one
            self.cpu.mem_write(self.at(address + i), bytes([byte]))

    def _pass(self, _cpu, _address, _size, _):
        self.events.append("EVENT:%d:0" % self.args(1))
        if p.TERRAIN in self.replace:
            self.back(0)


def comparable(kind, out):
    out = dict(out)
    if kind == "update":  # MGE has the live counters only
        out.pop("maps")
        out.pop("current")
    return out


def both(tot, mge, kind, case, state):
    got = []
    for o in (tot, mge):
        rng = random.Random()
        rng.setstate(state)
        got.append(comparable(kind, p.run_case(o, kind, copy.deepcopy(case), rng)))
    return got, rng.getstate()


def neutral(case):
    """The context without impassable terrain and without tiles that have both bits 0x82."""
    out = copy.deepcopy(case)
    out["impassable"] = 0
    out["imp"] = [i & ~0x80 if i & 0x82 == 0x82 else i for i in case["imp"]]
    return out


def fallout_case(rng):
    return {"w": 10, "h": 10, "flat": 0, "ter": [2] * 50, "imp": [0] * 50, "vis": [0] * 50, "own": [15] * 50,
            "seed": rng.randrange(1 << 31)}


def run_fallout(o, case):
    """One blast over nine clean land tiles: how many it pollutes."""
    o.reset()
    o.w(0x607652, 0, "<B")
    p.put_map(o, case, random.Random(1))
    o.w(p.RAND_STATE, case["seed"], "<I")
    o.call(p.BLAST, 4, 4)
    return {"polluted_tiles": sum(o.r(p.TILE_BASE + 6 * i + 1, "<B") >> 7 for i in range(50))}


# ---- track P's case record (tools/edition_case_check.py, totengine-edition-case/1) ----

def originals():
    """The two executables' bytes, or an exit that says what is missing."""
    if not os.environ.get("CIVTOT_HOME") or not os.environ.get("CIVMGE_HOME"):
        raise SystemExit("CIVTOT_HOME and CIVMGE_HOME are needed")
    return {"tot": (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes(),
            "mge": (Path(os.environ["CIVMGE_HOME"]) / "civ2.exe").read_bytes()}


def record(name, rule, data, routines, rows, fields, **more):
    """The stored case. It has no engine reading: the engine is run on the ToT side of the same
    contexts by the replay tests, which `engine_run` names."""
    try:
        import edition_case_check as cases
    except ImportError:
        raise SystemExit("tools/edition_case_check.py (track P) is needed to write a case")
    head = {
        "case": f"{rule}-{name}", "rule": {"id": rule, "reference": p.CLEANROOM},
        "profile": {"tot": p.TOT, "mge": "MGE 5.4.0f, Patch 3 (civ2.exe)"},
        "executables": {e: {"file": f, "sha256": hashlib.sha256(data[e]).hexdigest()}
                        for e, f in (("tot", "civ2.bak"), ("mge", "civ2.exe"))},
        "routines": routines, "initial_state": "synthetic, written into the mapped image of each executable",
        "supplied_inputs": "the seed of the CRT rand(), where a routine draws", "unknown": [], **more}
    return cases.build(head, rows, fields)


def row(name, inputs, one, two, run):
    """One context, run twice in each original."""
    out = {"case": name, "turn": None, "phase": name, "actor": inputs.get("owner"), "inputs": inputs}
    for label, o in (("tot", one), ("mge", two)):
        out[label] = run(o)
        if run(o) != out[label]:
            out.setdefault("unstable", {})[label] = True
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--out-dir", type=Path)
    args = parser.parse_args()
    data = originals()
    tot, mge = p.Original(data["tot"]), Mge(data["mge"])
    failed = False
    names = {"shield": ("intensity", p.SHIELD), "city": ("city", p.CITY), "tally": ("tally", p.TALLY), "update": ("pressure", p.UPDATE),
             "warm": ("pressure-and-terrain", p.UPDATE), "terrain": ("terrain", p.TERRAIN), "blast": ("blast-fallout", p.BLAST)}
    for kind, count in (*p.KINDS, ("blast", 100)):
        rng = random.Random(f"W05 {kind}")
        rows, left_out, why = [], 0, dict.fromkeys(("equal_without_impassable_terrain_and_flags_0x82", "different_with_a_blast", "unexplained"), 0)
        for _ in range(count):
            if kind == "blast":
                case = fallout_case(rng)
                rows.append(row(kind, case, tot, mge, lambda o: run_fallout(o, case)))
                why["different_with_a_blast"] += rows[-1]["tot"] != rows[-1]["mge"]
                continue
            case = p.CASES[kind](rng)
            state = rng.getstate()
            _, after = both(tot, mge, kind, case, state)
            rng.setstate(after)
            if kind == "update" and len(case["maps"]) > 1:
                left_out += 1
                continue

            def run(o, case=case):
                noise = random.Random()
                noise.setstate(state)
                return comparable(kind, p.run_case(o, kind, copy.deepcopy(case), noise))

            rows.append(row(kind, case, tot, mge, run))
            a, b = rows[-1]["tot"], rows[-1]["mge"]
            if a != b:
                if "imp" in case:
                    a, b = (run(o, neutral(case)) for o in (tot, mge))
                why["equal_without_impassable_terrain_and_flags_0x82" if a == b else
                    "different_with_a_blast" if "BLAST" in a.get("events", "") else "unexplained"] += 1
        failed |= why["unexplained"] > 0
        name, routine = names[kind]
        fields = sorted(rows[0]["tot"])
        out = record(name, "W05", data, {"tot": hex(routine), "mge": hex(ENTRIES[routine]),
                                         "correspondence": "both disassemblies read side by side; MGE entry from the Cleanroom's appendix"},
                     rows, fields, observation_boundary="the routine's return",
                     substitutions=["notices, views, redraws and the blast's animation: recorded",
                                    *(["the shield waste after the intensity: 0"] if kind == "shield" else []),
                                    *(["the terrain pass: recorded"] if kind == "update" else [])],
                     bounds="synthetic single-player state; one map" + (f"; {left_out} contexts with more maps left out" if left_out else ""),
                     causes_of_the_differences=why,
                     engine_run="crates/engine/src/pollution.rs, native_* tests, on the ToT side"
                     if kind != "blast" else "none for these contexts; the `city` contexts run the same blast")
        print(name, out["classification"], json.dumps({k: out["comparisons"]["mge_vs_tot"][k] for k in ("compared", "differing", "fields_differing")}),
              json.dumps({k: v for k, v in why.items() if v}))
        if args.out_dir:
            (args.out_dir / f"pollution-editions-{name}.json").write_text(json.dumps(out, indent=1, sort_keys=True) + "\n")
    if failed:
        raise SystemExit("a difference has no known cause")


if __name__ == "__main__":
    main()
