#!/usr/bin/env python3
"""Small reads of the unpatched ToT 1.1 civ2.bak that odd Rules ask about, executed under Unicorn.

rows: 0x412a2c, the reader of @COSMIC. The lines are given as text; only the search for the section (0x486659) and the read
of the next line of the file (0x4866dc) are left out. The first thirty bytes from 0x5f5eb8 are kept.
pace: 0x485ba8..0x485bdd, where the production chooser divides a unit's points by its strength and its moves. The type's
allowance, the move unit 0x5f5eb8, a strength of 2 and 1,000,000 points are given; "fault" is a division by zero.
Once as the original has it, once after ToTPP's library has written its patches for movement; the library leaves the
reader and its bounds (0x566a30) as they are, which is checked, and gives the byte for a product past 255 (`limit`).
"""

import argparse
import hashlib
import json
import os
import random
from pathlib import Path

from unicorn import UC_HOOK_CODE, UC_HOOK_INTR
from unicorn.x86_const import UC_X86_REG_EBP, UC_X86_REG_EIP, UC_X86_REG_ESP

import sea_transport_check as sea
import totpp_library as totpp

EVIDENCE = Path(__file__).resolve().parents[1] / "docs/evidence"
SHA256 = "f9d20fc09287e96ca6ee95118294ebbc4db857cc9da672608d89d10bb1a1fd14"
READER, SECTION, KEPT_ROWS = 0x412A2C, 0x486659, 30
LIMIT, HAS_ROWS, TOLD, UNPATCHED = 0x1001849C, 0x10039200, 0x100391FC, ((0x412995, 0x412DBA), (0x566A30, 0x566A70))
LINE, POINTER, NEXT_LINE, MOVE_UNIT, ALLOWANCE = 0x62D3F0, 0x628B6C, 0x4866DC, 0x5F5EB8, 0x5F470A


class Original(sea.Original):
    def __init__(self, binary):
        super().__init__(binary)
        self.fault = False
        self.cpu.hook_add(UC_HOOK_CODE, self._line, begin=NEXT_LINE, end=NEXT_LINE)
        self.cpu.hook_add(UC_HOOK_CODE, lambda cpu, *_: self._return(cpu, 1), begin=SECTION, end=SECTION)
        self.cpu.hook_add(UC_HOOK_INTR, self._interrupt)

    def _line(self, cpu, _address, _size, _):
        cpu.mem_write(LINE, next(self.lines, "0").encode() + b"\0")
        self.w(POINTER, LINE, "<I")
        self._return(cpu, 1)

    def _interrupt(self, cpu, number, _):
        # A division error, which finds no handler here; at the division by strength and moves alone.
        at = cpu.reg_read(UC_X86_REG_EIP)
        assert number in (0, 8) and at == 0x485BD8, (number, hex(at))
        self.fault = True
        cpu.emu_stop()

    def frame(self):
        self.fault = False
        self.cpu.reg_write(UC_X86_REG_EBP, 0x10E000)
        self.cpu.reg_write(UC_X86_REG_ESP, 0x10D000)

    def rows(self, rows):
        self.lines = iter([*map(str, rows), "11111111"])
        self.call(READER)
        return [self.r(MOVE_UNIT + i, "<b" if i >= 22 else "<B") for i in range(KEPT_ROWS)]

    def pace(self, allowance, unit):
        self.frame()
        self.w(MOVE_UNIT, unit, "<B")
        self.w(ALLOWANCE + 40 * 20, allowance, "<B")
        for off, value in ((0xF8, 20), (0x2A8, 2), (0x18, 1_000_000)):
            self.w(0x10E000 - off, value, "<i")
        self.cpu.emu_start(0x485BA8, 0x485BDD)
        return "fault" if self.fault else self.r(0x10E000 - 0x18, "<i")


def with_library(binary):
    original = Original(binary)
    before = [bytes(original.cpu.mem_read(a, z - a)) for a, z in UNPATCHED]
    library = totpp.Library(original, totpp.read(os.environ["CIVTOT_HOME"]), [totpp.MOVEMENT])
    assert before == [bytes(original.cpu.mem_read(a, z - a)) for a, z in UNPATCHED]
    return original, library


def build(binary):
    rng = random.Random("odd rules")
    every = [*range(-3, 26), 49, 50, 51, 99, 100, 101, 199, 200, 201, 255, 256, 300, 20000]
    files = [[value] * KEPT_ROWS for value in every] + [[rng.choice((*every, -100, -101)) for _ in range(KEPT_ROWS)] for _ in range(100)]
    original = Original(binary)
    csv = lambda row: ",".join(map(str, row))       # noqa: E731
    lines = [f"rows {csv(rows)} {csv(original.rows(rows))}" for rows in files]
    paces = [(moves * unit, unit) for unit in (1, 3, 10, 12, 60) for moves in range(256 // unit + 1) if moves * unit < 256]
    faults = 0
    for case in paces:
        result = original.pace(*case)
        lines.append(f"pace {csv(case)} {result}")
        if original.fault:
            # After a second fault the emulator's divisions raise none.
            original, faults = Original(binary), faults + 1
    patched, library = with_library(binary)
    for case in paces:
        lines.append(f"totpp-pace {csv(case)} {patched.pace(*case)}")
        assert not patched.fault
    patched.w(HAS_ROWS, 1, "<I")                      # as with a row of its for movement
    patched.w(TOLD, 1, "<I")                          # the box that tells of the first such type
    for unit in (3, 10, 12, 60):
        patched.w(MOVE_UNIT, unit, "<B")
        lines += [f"limit {moves},{unit} {library.call(LIMIT, 20, moves * unit)}" for moves in range(0, 100, 3)]
    vectors = ("# tools/odd_rules_check.py, ToT 1.1 civ2.bak: rows LINES BYTES; pace ALLOWANCE,MOVE-UNIT POINTS, totpp-pace with ToTPP's patches;\n"
               "# limit MOVES,MOVE-UNIT ALLOWANCE\n" + "\n".join(lines) + "\n")
    report = {
        "source": "native probe",
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "library": {"name": "TOTPP.dll 0.18.4, by TheNamelessOne", "sha256": totpp.SHA256},
        "rows": {"code": f"{READER:#x}", "files": len(files)},
        "pace": {"code": "0x485ba8..0x485bdd", "contexts": len(paces), "faults": faults},
        "vectors_sha256": hashlib.sha256(vectors.encode()).hexdigest(),
    }
    return {"odd-rules-vectors.txt": vectors, "odd-rules.json": json.dumps(report, indent=1, sort_keys=True) + "\n"}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="compare with the kept evidence")
    args = parser.parse_args()
    image = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    assert hashlib.sha256(image).hexdigest() == SHA256, "not the unpatched ToT 1.1 civ2.bak"
    for name, content in build(image).items():
        if args.check:
            assert (EVIDENCE / name).read_text() == content, f"{name} differs"
        else:
            (EVIDENCE / name).write_text(content)
    print("odd rules: evidence matches" if args.check else "odd rules: evidence written")
