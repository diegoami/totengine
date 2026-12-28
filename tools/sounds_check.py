#!/usr/bin/env python3
"""Which sound file the original asks for (#322): docs/sounds.md, the lines marked *run*.

Executes four pieces of the unpatched civ2.bak under Unicorn and records the names they ask for:

* play       - the play routine 0x45a4b0 for every number, with the file in each of its three folders or in
               none, and with Sound Effects off;
* attack     - the choice of an attack's sound, 0x542ee4..0x5435cb inside the battle 0x541425, for the 80 unit
               types of Original, SciFi and Fantasy (columns and @SOUNDS from the installation's Rules.txt),
               against a land unit and against an air unit;
* fall       - the sound at the end of a battle, 0x54404a..0x544185, for either side falling, by domain, type,
               city, missile flag and gun;
* production - the sound of a finished improvement or wonder, 0x4c7c3f..0x4c7d64.

Replaced: the file test 0x411f23 (the case answers), the mixer 0x5948a6 (its file is recorded; nothing is
heard), the disc lookup 0x52bc94/0x52be3d (none), the message pump 0x4029f0 and the wait 0x45a815.
The pieces inside larger routines start with a frame made here, so the conditions that lead to them are read,
not run.

usage: CIVTOT_HOME=... python3 tools/sounds_check.py [--write docs/evidence/sounds.json]
Without --write it compares with the recorded file. Needs unicorn.
"""
import hashlib
import json
import os
import struct
import sys
from pathlib import Path

from unicorn import UC_ARCH_X86, UC_HOOK_CODE, UC_MODE_32, Uc
from unicorn.x86_const import UC_X86_REG_EAX, UC_X86_REG_EBP, UC_X86_REG_EIP, UC_X86_REG_ESP

ROOT = Path(__file__).resolve().parent.parent
RECORD = ROOT / "docs/evidence/sounds.json"
BASE, STACK, STOP = 0x400000, 0x10000000, 0x20000000
PLAY, NAMES, COUNT = 0x45A4B0, 0x5D3C60, 0x85
FOLDERS = {"scenario": 0x5F5CF8, "family": 0x606A30, "installation": 0x61E4B0}
OPTIONS, TYPES, UNITS, UNIT_SOUNDS = 0x60763A, 0x5F4700, 0x607C58, 0x5F5AB8
CITY_ON_TILE, AI_RANDOM = 0x65B470, 0x5DD53C
FAMILIES = {"original": "Original", "scifi": "Scifi", "fantasy": "Fantasy"}


def image(path):
    raw = path.read_bytes()
    pe = struct.unpack_from("<I", raw, 0x3C)[0]
    count, optional = struct.unpack_from("<H", raw, pe + 6)[0], struct.unpack_from("<H", raw, pe + 20)[0]
    memory = bytearray(0x2C0000)
    for i in range(count):
        _, _, va, size, at = struct.unpack_from("<8sIIII", raw, pe + 24 + optional + 40 * i)
        memory[va:va + size] = raw[at:at + size]
    return bytes(memory), hashlib.sha256(raw).hexdigest()


class Machine:
    def __init__(self, memory):
        self.memory = memory
        self.cpu = cpu = Uc(UC_ARCH_X86, UC_MODE_32)
        cpu.mem_map(BASE, 0x300000)
        cpu.mem_map(STACK, 0x100000)
        cpu.mem_map(STOP, 0x1000)
        self.replace = {0x411F23: self.exists, 0x5948A6: self.mixer, 0x594A18: self.stop,
                        0x52BC94: lambda: 0, 0x52BE3D: lambda: 0, 0x4029F0: lambda: 0, 0x45A815: lambda: 0}
        for address in self.replace:
            cpu.hook_add(UC_HOOK_CODE, self.callee, begin=address, end=address)

    def reset(self, present=("installation",), sounds_on=True):
        self.cpu.mem_write(BASE, self.memory)
        self.log, self.present = [], present
        for name, address in FOLDERS.items():
            self.cpu.mem_write(address, name.encode() + b"\0")
        self.byte(OPTIONS, 0x10 if sounds_on else 0)

    def byte(self, at, value):
        self.cpu.mem_write(at, bytes([value & 0xFF]))

    def word(self, at, value):
        self.cpu.mem_write(at, struct.pack("<I", value & 0xFFFFFFFF))

    def argument(self, n):
        esp = self.cpu.reg_read(UC_X86_REG_ESP)
        return struct.unpack("<I", self.cpu.mem_read(esp + 4 + 4 * n, 4))[0]

    def text(self, at):
        return bytes(self.cpu.mem_read(at, 200)).split(b"\0")[0].decode("latin1")

    def exists(self):
        return int(self.text(self.argument(0)).split("\\")[0] in self.present)

    def mixer(self):
        self.log.append(self.text(self.argument(0)))
        return 0

    def stop(self):
        self.log.append("stop %#x" % self.argument(0))
        return 0

    def callee(self, cpu, address, _size, _data):
        cpu.reg_write(UC_X86_REG_EAX, self.replace[address]())
        esp = cpu.reg_read(UC_X86_REG_ESP)
        cpu.reg_write(UC_X86_REG_ESP, esp + 4)
        cpu.reg_write(UC_X86_REG_EIP, struct.unpack("<I", cpu.mem_read(esp, 4))[0])

    def call(self, address, *arguments):
        esp = STACK + 0xF0000
        self.cpu.mem_write(esp, struct.pack("<I", STOP) + b"".join(struct.pack("<I", a & 0xFFFFFFFF) for a in arguments))
        self.cpu.reg_write(UC_X86_REG_ESP, esp)
        self.cpu.emu_start(address, STOP, count=2_000_000)
        assert self.cpu.reg_read(UC_X86_REG_EIP) == STOP, hex(address)
        return self.log

    def piece(self, start, end, frame):
        ebp = STACK + 0x80000
        self.cpu.mem_write(ebp - 0x2000, bytes(0x2100))
        for offset, value in frame.items():
            self.word(ebp + offset, value)
        self.cpu.reg_write(UC_X86_REG_EBP, ebp)
        self.cpu.reg_write(UC_X86_REG_ESP, ebp - 0x2000)
        self.cpu.emu_start(start, end, count=2_000_000)
        assert self.cpu.reg_read(UC_X86_REG_EIP) == end, hex(self.cpu.reg_read(UC_X86_REG_EIP))
        return struct.unpack("<I", self.cpu.mem_read(ebp - 0xC0, 4))[0]


def sections(path):
    found, name = {}, None
    for line in path.read_text("latin1").splitlines():
        if line.startswith("@"):
            name = line.strip().upper()
            found[name] = []
        elif name:
            found[name].append(line)
    return found


def types(path):
    """(domain, range, attack, flags, sound) of the 80 types; the sound as 0x413c19 reads it."""
    parts, rows = sections(path), []
    for line in parts["@UNITS"][:80]:
        field = [f.strip() for f in line.split(";")[0].split(",")]
        if len(field) < 14:
            break
        rows.append([int(field[2]), int(field[4].rstrip(".")), int(field[5].rstrip("a")), int(field[13], 2), None])
    for row, line in zip(rows, parts.get("@SOUNDS", [])):
        if not line or line.startswith(";"):
            break
        if not line.startswith("<"):
            for mark in " \t,;":
                line = line.split(mark)[0]
            row[4] = line if "." in line else line + ".wav"
    return rows


def base(name):
    return name.rsplit("\\", 1)[-1]


def play(machine):
    names, order, lots = {}, {}, set()
    for number in range(COUNT + 1):
        machine.reset()
        log = machine.call(PLAY, number, 1, 0, 0)
        names["%02x" % number] = base(log[0]).upper() if log else None
    for seed in range(64):
        machine.reset()
        machine.word(AI_RANDOM, seed * 0x4000001)
        lots.add(base(machine.call(PLAY, 2, 1, 0, 0)[0]).upper())
        names["02"] = "CHEERS + lot"
    for number, name in names.items():
        if name and name.startswith("CHEERS"):
            names[number] = "CHEERS + lot"
    everything = tuple(FOLDERS)
    for present in (everything, everything[1:], everything[2:], ()):
        machine.reset(present)
        order[" ".join(present) or "none"] = machine.call(PLAY, 7, 1, 0, 0) or None
    machine.reset(sounds_on=False)
    off = machine.call(PLAY, 7, 1, 0, 0) or None
    machine.reset(sounds_on=False)
    stop = machine.call(PLAY, -0x6B, 1, 0, 0)
    return {"names": names, "cheers": sorted(lots), "found in": order, "sound effects off": off,
            "a negative number, sound effects off": stop}


def set_type(machine, number, row):
    at = TYPES + 40 * number
    machine.cpu.mem_write(at + 4, struct.pack("<I", row[3]))
    machine.byte(at + 9, row[0])
    machine.byte(at + 0xB, row[1])
    machine.byte(at + 0xC, row[2])


def attack(machine, home):
    result = {}
    for family, folder in FAMILIES.items():
        rows = types(home / folder / "Rules.txt")
        named, table = {}, {}
        for silent in (False, True):
            for number, row in enumerate(rows):
                seen = []
                for target in (0, 1):
                    machine.reset()
                    set_type(machine, number, row)
                    machine.byte(TYPES + 40 * 80 + 9, target)
                    machine.byte(UNITS + 8, number)
                    machine.byte(UNITS + 40 + 8, 80)
                    if row[4] and not silent:
                        machine.cpu.mem_write(STACK + 0x100, row[4].encode() + b"\0")
                        machine.word(UNIT_SOUNDS + 4 * number, STACK + 0x100)
                    gun = machine.piece(0x542EE4, 0x5435CB, {8: 0, -8: 1})
                    seen.append([base(machine.log[0]) if machine.log else None,
                                 text(machine, gun) if gun else None])
                (table if silent else named)[str(number)] = seen[0] if seen[0] == seen[1] else {"land": seen[0], "air": seen[1]}
        result[family] = {"with @SOUNDS": named, "without": table}
    return result


def text(machine, number):
    return machine.text(NAMES + 9 * number)


def fall(machine):
    result = {}
    for won in (0, 1):
        for domain in (0, 1, 2):
            for number in (5, 29, 30):
                for city in (-1, 3):
                    for missile in (0, 1):
                        for gun in (0, 0x28):
                            machine.reset()
                            loser = [domain, 1, 4, 0x1000 * missile]
                            set_type(machine, number, loser)
                            set_type(machine, 80, [0, 1, 4, 0])
                            machine.byte(UNITS + 8, 80 if won else number)
                            machine.byte(UNITS + 40 + 8, number if won else 80)
                            machine.word(CITY_ON_TILE, city)
                            machine.piece(0x54404A, 0x544185, {8: 0, -8: 1, -0xD4: won, -0xC0: gun})
                            key = "%s falls: domain %d, type %d%s%s%s" % (
                                "defender" if won else "attacker", domain, number, ", city" if city >= 0 else "",
                                ", missile" if missile else "", ", gun" if gun else "")
                            result[key] = base(machine.log[0]) if machine.log else None
    return result


def production(machine):
    result = {}
    for item in range(1, 67):
        machine.reset()
        wonder = item - 39 if item >= 39 else -1
        machine.piece(0x4C7C3F, 0x4C7D64, {-0x54: 1, -0x34: wonder, -0x20: item})
        name = base(machine.log[0])
        result[str(item)] = "CHEERS + lot" if name.startswith("CHEERS") else name
    return result


def main():
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        sys.exit(__doc__)
    memory, digest = image(Path(home) / "civ2.bak")
    machine = Machine(memory)
    report = {"scope": __doc__.split("\n\nusage")[0], "civ2.bak sha256": digest, "play": play(machine),
              "attack": attack(machine, Path(home)), "fall": fall(machine), "production": production(machine)}
    out = json.dumps(report, indent=1, sort_keys=False) + "\n"
    if len(sys.argv) == 3 and sys.argv[1] == "--write":
        Path(sys.argv[2]).write_text(out)
        print("written")
        return
    same = RECORD.read_text() == out
    print("sounds: %s" % ("as recorded" if same else "DIFFERENT from docs/evidence/sounds.json"))
    sys.exit(not same)


if __name__ == "__main__":
    main()
