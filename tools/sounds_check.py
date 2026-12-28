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

A fifth entry, tones, is not run but read by the script: from each of the 90 calls of the herald's answer 0x47a54b
it follows every branch to the text shown next, and notes the key in Game.txt with the tone (Y, 0 or N).

Replaced: the file test 0x411f23 (the case answers), the mixer 0x5948a6 (its file is recorded; nothing is
heard), the disc lookup 0x52bc94/0x52be3d (none), the message pump 0x4029f0 and the wait 0x45a815.
The pieces inside larger routines start with a frame made here, so the conditions that lead to them are read,
not run.

usage: CIVTOT_HOME=... python3 tools/sounds_check.py [--write docs/evidence/sounds.json]
Without --write it compares with the recorded file. Needs unicorn and capstone.
"""
import hashlib
import json
import os
import struct
import sys
from pathlib import Path

import capstone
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


ANSWER, AUDIENCE, APPEND, ADD_NUMBER = 0x47A54B, (0x448000, 0x454000), 0x4094F0, 0x40CEC0
TONES = {2: "Y", 3: "0", 4: "N"}
# Keys put together from parts. The parts, the bounds of the draws and the fixed numbers were read by hand.
ENDINGS = {"PROVOKE": "012", "PERHAPSSECRET": "01", "PERHAPSTHROWIN": "01", "TRIBUTE": "012389"}
STEMS = {"HATE": "NOTORIOUS", "BIG": "NOTORIOUS", "SMALL": "NOTORIOUS"}
# Here the key is put together before the call.
BEFORE = {0x44C4DB: "PERHAPSTHROWIN", 0x44D282: "PROVOKE", 0x44DDC1: "PROVOKE"}


def tones(memory):
    first, last = AUDIENCE
    engine = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    engine.skipdata = True
    code = list(engine.disasm(memory[first - BASE:last - BASE], first))
    index = {i.address: n for n, i in enumerate(code)}

    def key(at):
        word = memory[at - BASE:at - BASE + 40].split(b"\0")[0].decode("latin1")
        return word if len(word) > 2 and word.isalnum() and word == word.upper() else None

    def pushed(i):
        return key(int(i.op_str, 16)) if i.mnemonic == "push" and i.op_str.startswith("0x5d") else None

    def reached(start):
        found, seen, open_ends = {}, set(), [(start, None)]
        while open_ends:
            n, word = open_ends.pop()
            while (n, word) not in seen:
                seen.add((n, word))
                i = code[n]
                if pushed(i):
                    word, where = pushed(i), i.address
                    found_at = where
                if i.mnemonic == "ret" or i.mnemonic == "call" and (word or i.op_str == hex(ANSWER)):
                    if word:
                        found[word] = found_at
                    break
                if i.mnemonic == "jmp":
                    if not i.op_str.startswith("0x"):
                        break
                    n = index[int(i.op_str, 16)]
                    continue
                if i.mnemonic.startswith("j"):
                    open_ends.append((index[int(i.op_str, 16)], word))
                n += 1
        return found

    result, calls, used = {}, {}, set()
    for n, i in enumerate(code):
        if i.mnemonic != "call" or i.op_str != hex(ANSWER):
            continue
        tone = TONES[int(code[n - 1].op_str, 0)]
        if i.address in BEFORE:
            keys = [BEFORE[i.address]]
        else:
            found = reached(n + 1)
            used.update(found.values())
            keys = sorted(found)
        full = [STEMS.get(k, "") + k + e for k in keys for e in ENDINGS.get(k, [""])]
        calls[hex(i.address)] = [tone, full]
        for k in full:
            result.setdefault(k, set()).add(tone)
    # A second answer while the first still plays is ignored (0x47a5ba..0x47a5df): 0x453761 comes before this one.
    result["DOODY"] = {"Y"}
    calls["0x453761"][1] = ["DOODY", "DOODYALLY"]
    assert all(len(t) == 1 for t in result.values()), result
    shown = {k: [hex(i.address) for i in code if pushed(i) == k and i.address not in used] for k in result}
    return {"keys": {k: min(t) for k, t in sorted(result.items())}, "calls": calls,
            "the same key without an answer": {k: v for k, v in sorted(shown.items()) if v}}


def main():
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        sys.exit(__doc__)
    memory, digest = image(Path(home) / "civ2.bak")
    machine = Machine(memory)
    report = {"scope": __doc__.split("\n\nusage")[0], "civ2.bak sha256": digest, "play": play(machine),
              "attack": attack(machine, Path(home)), "fall": fall(machine), "production": production(machine), "tones": tones(memory)}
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
