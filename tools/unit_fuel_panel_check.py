#!/usr/bin/env python3
"""Original unit panel: the Moves line and an aircraft's fuel (#564).

Executes the unpatched civ2.bak info-panel redraw 0x533329 under Unicorn, in
the Moving Units mode (game mode word 1) with an active unit, on the harness
of tools/air_units_check.py (same map, terrain tables, unit and type
records, movement allowance 0x568da2). The routine writes the panel text
into the text buffer 0x62d3f0 with small append helpers and draws it with
0x42f810; the probe replaces those helpers by recorders, so the text is the
recorded token stream, and stops at the first drawn text, which is the
Moves line:

    Moves: <whole moves> [<fraction>/<divisor>] [ (<fuel>)]

The last part is written when the unit type's range (type byte +0x0b) is
1 or more: ((range - turns aloft) * allowance - spent) / divisor, in whole
moves, where the turns aloft are unit byte +0x0f, `allowance` is 0x568da2
(movement allowance with damage), `spent` is unit byte +0x0a and the divisor
is the byte 0x5f5eb8 (3 in the probe: the engine's thirds). The routine's
other draws, label lookups (0x409520) and the screen's layout helpers are
replaced by recorders or zero stubs; the vectors hold synthetic maps and
numbers only.

Contexts: any probe unit type of tools/air_units_check.py (land and sea
types, helicopters and missiles with range 0 or 1, fighters of range 1,
bombers of range 2, a range-4 type), perhaps damaged, part-way through its
movement and with any turns aloft up to its range.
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
import air_units_check as au  # noqa: E402
import sea_transport_check as sea  # noqa: E402

PANEL = 0x533329
TEXT = 0x62D3F0
MODE = 0x67A6E8
PANEL_ON = 0x65A99C
ACTIVE_FLAG = 0x5F5A6C
DIVISOR = 0x5F5EB8
# Callees replaced by a zero (cdecl; the caller pops its arguments), layout
# and drawing helpers of the panel.
ZERO = (0x532E2A, 0x576AB8, 0x402A10, 0x42F840, 0x45EA20, 0x576AD0, 0x5357B7)
# Thiscall helpers that pop their argument(s): address -> bytes popped.
THISCALL = {0x57BFA2: 4, 0x40C050: 4, 0x40C000: 0}
DRAW = 0x42F810
LABEL, CLEAR, COLON, SPACE, OPEN, CLOSE, NUMBER, CAT = (
    0x409520, 0x4094D0, 0x40CE10, 0x40CDF0, 0x40CE50, 0x40CE70, 0x40CEC0, 0x5B1230)


class Original(au.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.tokens = []
        add = self.cpu.hook_add
        for address in ZERO:
            add(UC_HOOK_CODE, self._fixed(0), begin=address, end=address)
        for address, pop in THISCALL.items():
            add(UC_HOOK_CODE, self._fixed(pop), begin=address, end=address)
        for address, hook in ((LABEL, self._label), (CLEAR, self._clear),
                              (COLON, self._text(":")), (SPACE, self._text(" ")),
                              (OPEN, self._text("(")), (CLOSE, self._text(")")),
                              (NUMBER, self._number), (CAT, self._cat), (DRAW, self._draw)):
            add(UC_HOOK_CODE, hook, begin=address, end=address)
        self.pristine = bytes(self.cpu.mem_read(0x400000, 0x400000))
        self.drawn = None

    def _fixed(self, pop):
        def hook(cpu, _address, _size, _):
            self._return(cpu, 0, pop)
        return hook

    def _arg(self, cpu, n):
        return struct.unpack("<i", cpu.mem_read(cpu.reg_read(self.sp) + 4 * n, 4))[0]

    def _label(self, cpu, _address, _size, _):
        self.tokens.append(f"L{self._arg(cpu, 1)}")
        self._return(cpu, 0)

    def _clear(self, cpu, _address, _size, _):
        self.tokens = []
        self._return(cpu, 0)

    def _text(self, text):
        def hook(cpu, _address, _size, _):
            self.tokens.append(text)
            self._return(cpu, 0)
        return hook

    def _number(self, cpu, _address, _size, _):
        self.tokens.append(str(self._arg(cpu, 1)))
        self._return(cpu, 0)

    def _cat(self, cpu, _address, _size, _):
        # strcat(TEXT, string): the fraction's "/".
        pointer = self._arg(cpu, 2)
        self.tokens.append(bytes(cpu.mem_read(pointer, 8)).split(b"\0")[0].decode("latin1"))
        self._return(cpu, 0)

    def _draw(self, cpu, _address, _size, _):
        self.drawn = list(self.tokens)
        cpu.emu_stop()


def random_case(rng):
    typ = rng.choice(list(au.UNIT_TYPES))
    domain, moves, rng_range = au.UNIT_TYPES[typ][:3]
    full = 3 * moves
    spent = rng.choice((0, 0, rng.randrange(full + 1), rng.randrange(full + 1), full, full - 1))
    damage = rng.choice((0, 0, rng.randrange(10 * au.UNIT_TYPES[typ][5])))
    counter = rng.randrange(rng_range + 1) if rng_range else 0
    if rng_range and rng.random() < 0.05:
        counter = rng_range + rng.randrange(2)  # a unit already past its range
    case = au.random_case(rng, "fly")
    mover = case["units"][0]
    mover.update(type=typ, spent=min(spent, 255), damage=damage, counter=counter,
                 veteran=int(rng.random() < 0.2), orders=0xFF)
    case["origin_city"] = False
    case["city_owner"] = -1
    return case


def run_case(o, case):
    mover = case["units"][0]
    au.setup(o, dict(case, direction=-1))
    o.w(MODE, 1, "<i")
    o.w(PANEL_ON, 1, "<i")
    o.w(ACTIVE_FLAG, 1, "<B")
    o.w(DIVISOR, 3, "<B")
    o.tokens, o.drawn = [], None
    o.cpu.mem_write(0x10F000, struct.pack("<I", sea.SENTINEL))
    o.cpu.reg_write(o.sp, 0x10F000)
    try:
        o.cpu.emu_start(PANEL, sea.SENTINEL, count=2_000_000)
    except Exception as error:  # an unstubbed callee would show up here
        raise AssertionError(f"panel stopped: {error}; tokens {o.tokens}") from error
    assert o.drawn is not None, f"no text drawn; tokens {o.tokens}"
    return (f"{mover['type']} {mover['owner']} {mover['spent']} {mover['damage']} {mover['counter']} "
            f"{mover['veteran']} {au.UNIT_TYPES[mover['type']][2]} {''.join(o.drawn)}")


HEADER = (
    "# type owner spent damage turns_aloft veteran range -> the panel's Moves text as recorded "
    "(L12 is label 12, \"Moves\"; the numbers are 0x40cec0's)\n"
    "# types (domain,moves,range): "
    + " ".join(f"{t}:{d},{m},{r}" for t, (d, m, r, *_rest) in au.UNIT_TYPES.items())
    + "\n# the movement-unit divisor byte 0x5f5eb8 is 3\n")


def run(binary, count, seed=5646):
    o = Original(binary)
    rng = random.Random(seed)
    return [run_case(o, random_case(rng)) for _ in range(count)]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path, help="JSON summary")
    parser.add_argument("--vectors", type=Path, help="one case per line")
    parser.add_argument("--cases", type=int, default=1000)
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    lines = run(binary, args.cases)
    text = HEADER + "\n".join(lines) + "\n"
    with_fuel = sum(1 for line in lines if line.rstrip().endswith(")"))
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routine": "0x533329 (info panel redraw), first drawn text",
        "replacement_callees": {
            "text helpers": "0x4094d0 clear, 0x409520 label, 0x40ce10 ':', 0x40cdf0 ' ', 0x40ce50 '(', "
                            "0x40ce70 ')', 0x40cec0 number, 0x5b1230 strcat: recorded as tokens",
            "0x42f810": "draw text: records the tokens and stops the run",
            "zero stubs": " ".join(f"{a:#x}" for a in ZERO),
            "thiscall stubs": " ".join(f"{a:#x}" for a in THISCALL),
            "as tools/air_units_check.py": "its harness's replacements",
        },
        "cases": len(lines),
        "with_fuel": with_fuel,
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
        "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({"cases": report["cases"], "with_fuel": with_fuel,
                      "vectors_sha256": report["vectors_sha256"]}))


if __name__ == "__main__":
    main()
