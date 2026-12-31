#!/usr/bin/env python3
"""What the size of a new world sets in the unpatched ToT 1.1 civ2.bak, executed under Unicorn.

flags: 0x417988..0x4179ec, behind the bounds of the size box: the two numbers of 0x6705a0 are given, the word 0x607640
is 0 as the box begins with (0x4176b2, checked), and is kept.
options: the store of the standard rules and of the customized ones (0x415e9a, 0x4161be), read as bytes.
"""

import argparse
import hashlib
import json
import os
from pathlib import Path

from unicorn.x86_const import UC_X86_REG_EBP, UC_X86_REG_ESP

import sea_transport_check as sea

EVIDENCE = Path(__file__).resolve().parents[1] / "docs/evidence"
SHA256 = "f9d20fc09287e96ca6ee95118294ebbc4db857cc9da672608d89d10bb1a1fd14"
SIZE, FLAGS, BEGIN, END = 0x6705A0, 0x607640, 0x417988, 0x4179EC
STORES, CLEARS = (0x415E9A, 0x4161BE), 0x4176B2
SIZES = [(40, 50), (50, 80), (75, 120), (20, 50), (100, 100), (250, 40), (40, 250), (30, 99), (30, 100), (50, 60),
         (59, 51), (60, 100), (59, 101), (61, 98), (75, 80), (77, 78), (20, 149), (20, 150), (24, 249), (24, 250)]


def build(binary):
    original = sea.Original(binary)
    word = lambda at: bytes(original.cpu.mem_read(at, 9))       # noqa: E731
    assert word(CLEARS) == bytes.fromhex("66c7054076600000 00".replace(" ", ""))
    options = []
    for at in STORES:
        code = word(at)
        assert code[:7] == bytes.fromhex("66c70538766000"), code.hex()
        options.append(int.from_bytes(code[7:9], "little"))
    lines = [f"options {','.join(map(str, sorted(options)))}"]
    for x, y in SIZES:
        original.cpu.reg_write(UC_X86_REG_EBP, 0x10E000)
        original.cpu.reg_write(UC_X86_REG_ESP, 0x10D000)
        original.w(SIZE, x, "<h"), original.w(SIZE + 2, y, "<h"), original.w(FLAGS, 0, "<H")
        original.cpu.emu_start(BEGIN, END)
        lines.append(f"flags {x} {y} {original.r(FLAGS, '<H')}")
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    assert hashlib.sha256(binary).hexdigest() == SHA256
    vectors = build(binary)
    report = json.dumps({
        "source": "civ2.bak", "sha256": SHA256, "addresses": {"flags": "0x417988..0x4179ec", "options": [hex(a) for a in STORES]},
        "vectors": "new-game-size-vectors.txt", "vectors_sha256": hashlib.sha256(vectors.encode()).hexdigest(), "sizes": len(SIZES),
    }, indent=2) + "\n"
    for name, text in (("new-game-size-vectors.txt", vectors), ("new-game-size.json", report)):
        if parser.parse_args().write:
            (EVIDENCE / name).write_text(text)
        assert (EVIDENCE / name).read_text() == text, name
    print(f"{len(SIZES)} sizes equal")


if __name__ == "__main__":
    main()
