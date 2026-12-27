#!/usr/bin/env python3
"""Which saves and scenarios the unpatched civ2.bak opens, asked of its own loader under Unicorn, on the installed files.

`0x461033` opens the file, reads the word `CIVILIZE` and the version, asks `0x45f0f8` about the version and reads the first
blocks with `0x45f132`. A file is "read on" when it gets to `0x4611c1`, behind both; the rest of the loader is not run. A
refused one returns a number, for which the block `0x463e69..0x463f4f` names a message. `0x460c25`, the second function
that opens such files, is asked the same up to `0x460d9a`. The version check is also run for all 65,536 numbers.

Replaced: the C library's file functions (they read the installed file), its start-up calls, and the message box.
The multiplayer edition's files are read as data; its program is not run and not read. Only counts, version numbers and
names leave this program.

  python3 tools/old_save_check.py --write | --check      (CIVTOT_HOME, CIVMGE_HOME, the probe Python)
"""
import argparse
import json
import os
import struct
import sys
from collections import Counter
from pathlib import Path

REPORT = Path(__file__).resolve().parent.parent / "docs/evidence/old-saves.json"
LOAD, READ_ON, SECOND, SECOND_ON, VERSION = 0x461033, 0x4611C1, 0x460C25, 0x460D9A, 0x45F0F8
ANSWER, ANSWERED, BOX = 0x463E69, 0x463F4F, 0x41B190
FOPEN, FCLOSE, FREAD, FGETC = 0x5B1920, 0x5B1950, 0x5B3810, 0x5B4920
PREPARE, LOG = 0x45F43E, 0x58FA97
STOP, STACK, NAME, HANDLE = 0x100000, 0x13F000, 0x101000, 0x77


class Original:
    def __init__(self, binary):
        from unicorn import Uc, UC_ARCH_X86, UC_MODE_32, UC_HOOK_CODE
        from unicorn.x86_const import UC_X86_REG_EAX, UC_X86_REG_EBP, UC_X86_REG_EIP, UC_X86_REG_ESP
        self.ax, self.bp, self.ip, self.sp = UC_X86_REG_EAX, UC_X86_REG_EBP, UC_X86_REG_EIP, UC_X86_REG_ESP
        cpu = self.cpu = Uc(UC_ARCH_X86, UC_MODE_32)
        cpu.mem_map(0x100000, 0x40000)
        cpu.mem_map(0x400000, 0x400000)
        pe = struct.unpack_from("<I", binary, 0x3C)[0]
        count, optional = (struct.unpack_from("<H", binary, pe + o)[0] for o in (6, 20))
        for i in range(count):
            _, address, size, raw = struct.unpack_from("<IIII", binary, pe + 24 + optional + 40 * i + 8)
            if size:
                cpu.mem_write(0x400000 + address, binary[raw:raw + size])
        self.clean = bytes(cpu.mem_read(0x5D0000, 0xC0000))
        self.stubs = {FOPEN: self.fopen, FCLOSE: lambda a: 0, FREAD: self.fread, FGETC: self.fgetc,
                      PREPARE: lambda a: 0, LOG: lambda a: 0, BOX: self.box}
        for address in self.stubs:
            cpu.hook_add(UC_HOOK_CODE, self.stub, begin=address, end=address)
        self.data, self.at, self.message, self.opened = b"", 0, None, 0

    def text(self, address):
        return bytes(self.cpu.mem_read(address, 64)).split(b"\0")[0].decode("latin-1")

    def stub(self, cpu, address, _size, _):
        esp = cpu.reg_read(self.sp)
        back, *args = struct.unpack("<5I", cpu.mem_read(esp, 20))
        cpu.reg_write(self.ax, self.stubs[address](args) & 0xFFFFFFFF)
        cpu.reg_write(self.sp, esp + 4)
        cpu.reg_write(self.ip, back)

    def fopen(self, _):
        self.at, self.opened = 0, self.opened + 1
        return HANDLE

    def fread(self, a):
        address, size, count, handle = a
        assert handle == HANDLE
        whole = min(count, (len(self.data) - self.at) // size)
        self.cpu.mem_write(address, self.data[self.at:self.at + whole * size])
        self.at += whole * size
        return whole

    def fgetc(self, a):
        assert a[0] == HANDLE
        if self.at >= len(self.data):
            return -1
        self.at += 1
        return self.data[self.at - 1]

    def box(self, a):
        self.message = self.text(a[0])
        return 0

    def call(self, address, argument, on=None):
        """What the function returned, or None when it came to `on`."""
        cpu = self.cpu
        cpu.mem_write(STACK, struct.pack("<2I", STOP, argument))
        cpu.reg_write(self.sp, STACK)
        hook = None
        if on:
            from unicorn import UC_HOOK_CODE
            hook = cpu.hook_add(UC_HOOK_CODE, lambda c, *_: c.emu_stop(), begin=on, end=on)
        cpu.emu_start(address, STOP, count=3_000_000)
        if hook:
            cpu.hook_del(hook)
        ended = cpu.reg_read(self.ip)
        assert ended in (STOP, on), f"{ended:x}"
        return None if ended == on else cpu.reg_read(self.ax)

    def ask(self, data):
        """How the loader answers this file, the message it names, and how far the file was read."""
        self.cpu.mem_write(0x5D0000, self.clean)
        self.cpu.mem_write(NAME, b"C:\\A.SCN\0")
        self.data, self.message, self.opened = data, None, 0
        first = self.call(LOAD, NAME, READ_ON)
        read = self.at
        assert self.opened == 1
        if first is not None:
            # The caller's block behind the call: it takes the number from eax.
            self.cpu.reg_write(self.bp, STACK)
            self.cpu.reg_write(self.sp, STACK - 0x2000)
            self.cpu.emu_start(ANSWER + 3, ANSWERED, count=1000)
        self.cpu.mem_write(0x5D0000, self.clean)
        second = self.call(SECOND, NAME, SECOND_ON)
        return first, self.message, read, second


def installed(root):
    for path in sorted(Path(root).rglob("*")):
        if path.suffix.lower() in (".scn", ".sav") and path.is_file() and path.stat().st_size > 12:
            yield path


def measure(tot, mge):
    original = Original((Path(tot) / "civ2.bak").read_bytes())
    report = {"opened version numbers of 65536": [v for v in range(0x10000) if original.call(VERSION, v)], "files": {}}
    for edition, root in (("Test of Time", tot), ("Multiplayer Gold", mge)):
        seen = {}
        for path in installed(root):
            data = path.read_bytes()
            first, message, read, second = original.ask(data)
            assert (first is None) == (second is None)
            version, = struct.unpack_from("<H", data, 10)
            key = (f"0x{version:02x}", "read on" if first is None else f"refused ({first}): {message}", read)
            seen.setdefault(key, Counter())[path.suffix.lower()] += 1
        report["files"][edition] = [
            {"version": v, "answer": answer, "bytes read": read, "count": dict(sorted(c.items()))}
            for (v, answer, read), c in sorted(seen.items())]
    # The number is what is refused: the same file under other numbers, and a file of today's under an old one.
    old = next(p for p in installed(mge) if p.suffix.lower() == ".scn").read_bytes()
    new = (Path(tot) / "FallRome/ROMFALL.scn").read_bytes()
    under = lambda data, v: data[:10] + struct.pack("<H", v) + data[12:]
    say = lambda a: "read on" if a[0] is None else a[1]
    report["same file, another number"] = {
        "an MGE scenario as 0x32": say(original.ask(under(old, 0x32))),
        "Fall of Rome as 0x27": say(original.ask(under(new, 0x27))),
        "Fall of Rome without its first word": say(original.ask(b"X" + new[1:])),
    }
    return report


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--write", action="store_true")
    p.add_argument("--check", action="store_true")
    a = p.parse_args()
    tot, mge = os.environ.get("CIVTOT_HOME"), os.environ.get("CIVMGE_HOME")
    if not (tot and mge):
        print("skipping: CIVTOT_HOME and CIVMGE_HOME are both needed")
        return 0
    report = measure(tot, mge)
    text = json.dumps(report, indent=1) + "\n"
    print(text, end="")
    if a.write:
        REPORT.write_text(text)
    if a.check and REPORT.read_text() != text:
        print("differs from", REPORT)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
