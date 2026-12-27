#!/usr/bin/env python3
"""Which saves and scenarios the unpatched civ2.bak opens, asked of its own loader under Unicorn, on the installed files.

`0x461033` opens the file, reads the word `CIVILIZE` and the version, asks `0x45f0f8` about the version and reads the first
blocks with `0x45f132`. A file is "read on" when it gets to `0x4611c1`, behind both; the rest of the loader is not run. A
refused one returns a number, for which the block `0x463e69..0x463f4f` names a message. `0x460c25`, the second function
that opens such files, is asked the same up to `0x460d9a`. The version check is also run for all 65,536 numbers.

**Converted files.** The conversion is ToTEngine's own (`tot_kit::old_save`), the judge is the original: its loader runs on
every converted file to the end of what it reads (`0x4622ea`), has to come to the file's last byte, and what then
stands in its memory is compared with the old file as read by this program's own reader (`Old`), by the original's own
questions where there are any: the terrain `0x5700ff`, the owner of a tile `0x570169`, the city on it `0x57042e`, the
buildings `0x43002e`. Controls: all of today's files, and files spoilt on purpose.

Replaced: the C library's file functions (they read the installed file), memory, the message box, and the calls that
read the folder's rules and pictures or draw. The older edition's files are read as data; its program is not run and
not read. Only counts, version numbers, names and hashes leave this program.

  cargo build --release -p tot-kit --example convert_old
  python3 tools/old_save_check.py --write | --check      (CIVTOT_HOME, CIVMGE_HOME, the probe Python)
"""
import argparse
import json
import os
import struct
import subprocess
import sys
import tempfile
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REPORT = ROOT / "docs/evidence/old-saves.json"
VECTORS = ROOT / "docs/evidence/old-saves-vectors.txt"
LOAD, READ_ON, SECOND, SECOND_ON, VERSION = 0x461033, 0x4611C1, 0x460C25, 0x460D9A, 0x45F0F8
ANSWER, ANSWERED, BOX = 0x463E69, 0x463F4F, 0x41B190
EVENTS_READ = 0x4622EA                                # behind the last thing the loader reads
FOPEN, FCLOSE, FREAD, FGETC = 0x5B1920, 0x5B1950, 0x5B3810, 0x5B4920
PREPARE, LOG = 0x45F43E, 0x58FA97
# Windows, the rules of the folder, and the pictures: none of them reads the file.
ELSEWHERE = (0x4191AB, 0x4BE792, 0x46D7ED, 0x460EAB, 0x5B3DC0, 0x411F23, 0x418B26, 0x46D730, 0x47DE0B, 0x47DD64, 0x43ABC1,
             0x546FE8, 0x59A039, 0x59A0A6, 0x58A338, 0x58AF9C, 0x577774)
ALLOC, LOCK, HEAP = 0x49AD00, 0x456B90, 0x900000
STOP, STACK, NAME, HANDLE = 0x100000, 0x13F000, 0x101000, 0x77


class Original:
    def __init__(self, binary):
        from unicorn import Uc, UcError, UC_ARCH_X86, UC_MODE_32, UC_HOOK_CODE
        self.fault = UcError
        from unicorn.x86_const import UC_X86_REG_EAX, UC_X86_REG_EBP, UC_X86_REG_EIP, UC_X86_REG_ESP
        self.ax, self.bp, self.ip, self.sp = UC_X86_REG_EAX, UC_X86_REG_EBP, UC_X86_REG_EIP, UC_X86_REG_ESP
        cpu = self.cpu = Uc(UC_ARCH_X86, UC_MODE_32)
        cpu.mem_map(0x100000, 0x40000)
        cpu.mem_map(0x400000, 0x400000)
        cpu.mem_map(HEAP, 0x1000000)
        pe = struct.unpack_from("<I", binary, 0x3C)[0]
        count, optional = (struct.unpack_from("<H", binary, pe + o)[0] for o in (6, 20))
        for i in range(count):
            _, address, size, raw = struct.unpack_from("<IIII", binary, pe + 24 + optional + 40 * i + 8)
            if size:
                cpu.mem_write(0x400000 + address, binary[raw:raw + size])
        self.clean = bytes(cpu.mem_read(0x5D0000, 0xC0000))
        self.stubs = {FOPEN: self.fopen, FCLOSE: lambda a: 0, FREAD: self.fread, FGETC: self.fgetc,
                      PREPARE: lambda a: 0, LOG: lambda a: 0, BOX: self.box,
                      ALLOC: self.alloc, LOCK: lambda a: a[0], **{a: lambda _: 0 for a in ELSEWHERE}}
        for address in self.stubs:
            cpu.hook_add(UC_HOOK_CODE, self.stub, begin=address, end=address)
        self.data, self.at, self.message, self.opened, self.heap = b"", 0, None, 0, HEAP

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

    def alloc(self, a):
        at, self.heap = self.heap, self.heap + (a[0] + 15 & ~15)
        return at

    def box(self, a):
        self.message = self.text(a[0])
        return 0

    def call(self, address, *arguments, on=None):
        """What the function returned, or None when it came to `on`."""
        cpu = self.cpu
        cpu.mem_write(STACK, struct.pack(f"<{len(arguments) + 1}I", STOP, *arguments))
        cpu.reg_write(self.sp, STACK)
        hook = None
        if on:
            from unicorn import UC_HOOK_CODE
            hook = cpu.hook_add(UC_HOOK_CODE, lambda c, *_: c.emu_stop(), begin=on, end=on)
        cpu.emu_start(address, STOP, count=30_000_000)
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
        first = self.call(LOAD, NAME, on=READ_ON)
        read = self.at
        assert self.opened == 1
        if first is not None:
            # The caller's block behind the call: it takes the number from eax.
            self.cpu.reg_write(self.bp, STACK)
            self.cpu.reg_write(self.sp, STACK - 0x2000)
            self.cpu.emu_start(ANSWER + 3, ANSWERED, count=1000)
        self.cpu.mem_write(0x5D0000, self.clean)
        second = self.call(SECOND, NAME, on=SECOND_ON)
        return first, self.message, read, second


    def load(self, data):
        """Whether the whole loader took the file, and how far it read."""
        self.cpu.mem_write(0x5D0000, self.clean)
        self.cpu.mem_write(NAME, b"C:\\A\\A.SCN\0")
        self.data, self.message, self.heap = data, None, HEAP
        try:
            return self.call(LOAD, NAME, on=EVENTS_READ) is None, self.at
        except (AssertionError, self.fault):
            return False, self.at

    def read(self, form, address):
        got = struct.unpack("<" + form, self.cpu.mem_read(address, struct.calcsize("<" + form)))
        return got[0] if len(got) == 1 else got


class Old:
    """An older file by the published layout: this program's own reader, not the converter's."""

    def __init__(self, d):
        u = struct.unpack_from
        self.number, = u("<H", d, 10)
        self.few = self.number == 0x27
        g = self.game = 12
        advances, kinds = (93, 54) if self.few else (100, 62)
        self.kinds = kinds
        # Behind the two rows by advance of 0x27 everything lies 14 bytes earlier.
        back = 14 if self.few else 0
        self.head = d[g:g + 0x36]
        self.first, self.known = d[g + 0x36:][:advances], d[g + 0x36 + advances:][:advances]
        self.wonders = u("<28h", d, g + 0xFE - back)
        self.tail = d[g + 0xFE - back:g + 0x14A - back]
        names = g + 0x14A - back
        self.names = d[names:names + 8 * 242]
        self.flags, = u("<H", d, g + 8)
        at = names + 8 * 242
        self.civs = []
        for _ in range(8):
            c = {"word": u("<H", d, at)[0], "gold": u("<i", d, at + 2)[0], "start": d[at + 6:at + 0x58]}
            if self.few:
                p = at + 0x58
                c["knows"], c["army"] = d[p:p + 12], d[p + 12:p + 26]
                c["sources"] = d[p + 26:p + 119]
                p += 119
                c["counts"] = [d[p + 54 * k:p + 54 * k + 54] for k in range(3)]
                p += 163
            else:
                c["knows"], c["army"] = d[at + 0x58:at + 0x65], d[at + 0x66:at + 0x74]
                c["sources"] = d[at + 0x74:at + 0xD8]
                c["counts"] = [d[at + 0xD8 + 62 * k:at + 0xD8 + 62 * k + 62] for k in range(3)]
                p = at + 0x192
            c["regions"] = [d[p:p + 128], d[p + 128:p + 256]] + [d[p + 256 + 64 * k:p + 320 + 64 * k] for k in range(5)]
            c["rest"] = d[p + 576:p + 642]
            c["goals"] = [u("<2h2b", d, p + 642 + 6 * k) for k in range(64)]
            at = p + 0x402
            self.civs.append(c)
        self.w, self.h, self.area, self.flat, self.seed, across, down = u("<3h2H2h", d, at)
        at += 14
        self.memories = [d[at + k * self.area:at + (k + 1) * self.area] for k in range(7)]
        at += 7 * self.area
        self.tiles = [d[at + 6 * t:at + 6 * t + 6] for t in range(self.area)]
        at += 6 * self.area
        self.work = d[at:at + 2 * across * down]
        at += len(self.work)
        self.regions = [d[at + 16 * k:at + 16 * k + 16] for k in range(64)]
        at += 1024
        units, cities = u("<2h", d, g + 0x2E)
        # 0x2c has a number behind each record, 0 for a unit or city that is gone; a unit's has two bytes more.
        own = self.number == 0x2C
        size = 32 if own else 26
        self.units = [d[at + size * k:at + size * k + 26] for k in range(units)]
        self.unit_lives = [not own or any(d[at + size * k + 26:at + size * k + 30]) for k in range(units)]
        at += size * units
        size = 88 if own else 84
        self.cities = [d[at + size * k:at + size * k + 84] for k in range(cities)]
        self.city_lives = [not own or any(d[at + size * k + 84:at + size * k + 88]) for k in range(cities)]
        at += size * cities
        # Some authors' files say one owner in a city's record and another on its tile.
        self.odd = set()
        for k, c in enumerate(self.cities):
            x, y = u("<2h", c)
            tile = self.tiles[y * (self.w // 2) + x // 2] if self.city_lives[k] else None
            if tile and tile[5] >> 4 != c[8]:
                self.odd.add(k)
        self.leaders, self.cursor = d[at:at + 63], d[at + 63:at + 67]
        at += 67 + 48 * (1 if d[g + 0x1A] == 0 else bin(d[g + 0x23]).count("1"))
        self.power, self.layout, self.views = d[at:at + 1200], d[at + 1200:at + 1306], d[at + 1306:at + 1386]
        at += 1386
        self.scenario = None
        if self.flags & 0xC0:
            self.scenario = d[at:at + 100]
            at += 100
        self.fallen = d[at:at + 0x152]
        assert at + 0x152 == len(d), "the layout does not come out at the file's end"


def compare(o, old):
    """Everything that differs between the old file and the original's memory after loading its conversion."""
    wrong = Counter()

    def same(what, a, b):
        wrong[what] += a != b

    signed = lambda v: v - (v >> 31 << 32)
    raw = lambda address, n: bytes(o.cpu.mem_read(address, n))
    pad = lambda data, n: bytes(data) + bytes(n - len(data))
    game = 0x607638
    # Not the options: behind the loader its caller puts the player's own in their place (0x463e6f..0x463e87).
    same("game: rules", raw(game, 2), old.head[:2])
    loaded = o.read("H", game + 8)
    # The loader itself makes a file saved as a scenario one, and forgets that it was only saved.
    same("game: flags", (loaded | 0x40) & 0xFFEF, (old.flags | 0x40 | (0x80 if old.flags & 0x40 else 0)) & 0xFFEF)
    same("game: turn, year", raw(game + 0x10, 6), old.head[0x10:0x16])
    same("game: active unit to the ranks", raw(game + 0x16, 9), old.head[0x16:0x1F])
    same("game: difficulty to the start", raw(game + 0x20, 5), old.head[0x20:0x25])
    same("game: opponents", o.read("B", game + 0x25), (bin(old.head[0x22]).count("1") - 1 - (old.head[0x22] & 1)) & 0xFF)
    same("game: warming and counts", raw(game + 0x26, 0x10), old.head[0x26:0x36])
    same("advances: first, known by", raw(game + 0x36, 200), pad(old.first, 100) + pad(old.known, 100))
    same("wonders", o.read("28h", game + 0xFE), old.wonders)
    same("history and ranks", raw(game + 0xFE, 0x4C), old.tail)
    same("names", raw(0x5F5EF0, 0x790), old.names)
    for c, want in enumerate(old.civs):
        at = 0x5F68A0 + 3348 * c
        same("civ: flags, gold", (o.read("H", at), o.read("i", at + 10)), (want["word"], want["gold"]))
        same("civ: research, treaties, attitudes", raw(at + 14, 82), want["start"])
        same("civ: advances", raw(at + 96, 13), pad(want["knows"], 13))
        same("civ: army", raw(at + 110, 14), want["army"])
        same("civ: sources", raw(at + 124, 100), pad(want["sources"], 100))
        for k in range(3):
            same("civ: counts by kind", raw(at + 224 + 80 * k, 80), pad(want["counts"][k], 80))
        place = at + 464
        for k, table in enumerate(want["regions"]):
            wide = 512 if k < 2 else 256
            same("civ: regions", raw(place, wide), pad(table, wide))
            place += wide
        same("civ: contacts, throne room, spaceship", raw(place, 66), want["rest"])
        goals = [o.read("3h2b", place + 66 + 8 * k) for k in range(64)]
        same("civ: goals", goals, [(x, y, 0, role, first) for x, y, role, first in want["goals"]])
    same("map: size, seed", o.read("4hH3h", 0x6705A0), (old.w, old.h, old.area, old.flat, old.seed, *o.read("2h", 0x6705AA), 0))
    tiles = o.read("I", 0x5DEAA8)
    same("map: tiles", raw(tiles, 6 * old.area), b"".join(old.tiles))
    for k in range(7):
        same("map: memories", raw(o.read("I", 0x5DEAD4 + 4 * k), old.area), old.memories[k])
    half = len(old.work) // 2
    for k in range(2):
        same("map: work", raw(o.read("I", 0x5DEAF0 + 4 * k), half), old.work[k * half:][:half])
    for k in range(256):
        want = old.regions[k][:15] + bytes(24) + old.regions[k][15:] if k < 64 else bytes(40)
        same("map: regions", raw(0x61BCA8 + 40 * k, 40), want)
    for t in range(0, old.area, 37):
        y, x = divmod(t, old.w // 2)
        x = 2 * x + (y & 1)
        same("asked: terrain", o.call(0x5700FF, x, y, 0) & 0xF, old.tiles[t][0] & 0xF)
    for k, want in enumerate(old.units):
        u = raw(0x607C58 + 40 * k, 40)
        same("unit: place", struct.unpack_from("<3h", u), (*struct.unpack_from("<2h", want), 0))
        same("unit: kind to aid", u[6:17], want[4:15])
        # The same orders by name, where Test of Time has put one more before "Go to".
        same("unit: orders", u[17], {11: 12, 27: 28}.get(want[15], want[15]))
        same("unit: home to destination", u[18:24], want[16:22])
        same("unit: stack", u[26:30], want[22:26])
        same("unit: alive", struct.unpack_from("<I", u, 30)[0] != 0, old.unit_lives[k])
    for k, want in enumerate(old.cities):
        c = raw(0x5FD150 + 92 * k, 92)
        x, y = struct.unpack_from("<2h", want)
        same("city: place", struct.unpack_from("<3h", c), (x, y, 0))
        same("city: flags to worked tiles", c[6:54], want[4:52])
        same("city: trade to unrest", c[60:86], want[58:84])
        same("city: alive", struct.unpack_from("<I", c, 86)[0] != 0, old.city_lives[k])
        making, now = struct.unpack("bb", bytes([want[57], c[59]]))
        # By name: from the spaceship's first part on, Test of Time's numbers are one higher.
        same("city: production", now, making if making > -35 else making - 1)
        built = int.from_bytes(want[52:57], "little")
        for b in range(1, 35):
            same("asked: buildings", o.call(0x43002E, k, b) != 0, built >> b & 1 != 0)
        same("asked: transporter", o.call(0x43002E, k, 35) != 0, False)
        if not old.city_lives[k] or k in old.odd:
            continue
        same("asked: city on its tile", signed(o.call(0x57042E, x, y, 0)), struct.unpack("b", want[8:9])[0])
        same("asked: owner of its tile", signed(o.call(0x570169, x, y, 0)), struct.unpack("b", want[8:9])[0])
    same("leaders", b"".join(raw(0x606F48 + 60 * k + 3, 1) + raw(0x606F48 + 60 * k + 5, 1) + raw(0x606F48 + 60 * k + 4, 1)
                             for k in range(21)), old.leaders)
    same("power history", raw(0x6077A0, 1200), old.power)
    if old.scenario:
        same("scenario parameters", raw(0x5F5E50, 100), old.scenario)
    same("fallen civs", raw(0x606B38, 0x152), old.fallen)
    return wrong


def fnv(data):
    h = 0xCBF29CE484222325
    for b in data:
        h = (h ^ b) * 0x100000001B3 & 0xFFFFFFFFFFFFFFFF
    return h


def converted(original, tot, mge, spoil=True):
    """The conversion's part of the report, and a line for each file. `spoil` works on the first one, Rome."""
    tool = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")) / "release/examples/convert_old"
    lines, checks, bad, odd = [], Counter(), Counter(), 0
    with tempfile.TemporaryDirectory() as out:
        subprocess.run([tool, mge, out], check=True)
        for line in (Path(out) / "list").read_text().splitlines():
            number, name = line.split(" ", 1)
            data, source = (Path(out) / number).read_bytes(), (Path(mge) / name).read_bytes()
            old = Old(source)
            taken, at = original.load(data)
            wrong = compare(original, old) if taken else Counter({"not taken": 1})
            checks.update(wrong.keys())
            bad.update({k: v for k, v in wrong.items() if v})
            odd += len(old.odd)
            lines.append(f"{name}|0x{old.number:x}|{len(source)}|{fnv(source):016x}|{len(data)}|{fnv(data):016x}|"
                         f"{'read to the end' if taken and at == len(data) else f'stopped at {at}'}|{old.w}x{old.h}|"
                         f"{len(old.units)}|{len(old.cities)}|{sum(wrong.values())}")
        some = (Path(out) / "0").read_bytes()
    today = [original.load(p.read_bytes()) == (True, p.stat().st_size) for p in installed(tot)
             if p.read_bytes()[10] == 0x32 and p.suffix.lower() == ".scn"]
    if not spoil:
        return {"files": len(lines), "read to the end": sum("|read to the end|" in x for x in lines),
                "kinds of comparison": sorted(checks), "differences": dict(bad),
                "cities whose tile has another owner in the old file already": odd}, lines
    # What the comparison says to a conversion with one mistake in it: Rome, with its last city's or unit's record spoilt.
    first = Old((Path(mge) / lines[0].split("|")[0]).read_bytes())
    behind = 63 + 4 + 60 + 1386 + 100 + 340
    city, unit = len(some) - behind - 92, len(some) - behind - 92 * len(first.cities) - 40
    spoilt = {"cut short by one byte": "taken" if original.load(some[:-1])[0] else "not taken"}
    for what, at in (("a unit's orders one higher", unit + 17), ("a city's production one lower", city + 59),
                     ("a city's buildings", city + 55), ("a goal's map", 2944 + 3348 + 464 + 2304 + 66 + 4)):
        data = bytearray(some)
        data[at] = data[at] + 1 & 0xFF
        assert original.load(bytes(data))[0]
        spoilt[what] = dict(compare(original, first).items() - {(k, 0) for k in checks})
    report = {"files": len(lines), "read to the end": sum("|read to the end|" in x for x in lines),
              "kinds of comparison": sorted(checks), "differences": dict(bad),
              "today's scenarios, read to the end by the same run": f"{sum(today)} of {len(today)}", "spoilt": spoilt}
    return report, lines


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
    report["converted"], lines = converted(original, tot, mge)
    return report, lines


HEADER = ("# file | its number | bytes | fnv64 | converted: bytes | fnv64 | civ2.bak's loader | map | units | cities | differences "
          "(tools/old_save_check.py; replayed by tot-kit's old_save_install)\n")


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--write", action="store_true")
    p.add_argument("--check", action="store_true")
    p.add_argument("--folder", help="convert and compare the older files under this folder instead, and print the result")
    a = p.parse_args()
    tot, mge = os.environ.get("CIVTOT_HOME"), os.environ.get("CIVMGE_HOME")
    if a.folder and tot:
        original = Original((Path(tot) / "civ2.bak").read_bytes())
        report, lines = converted(original, tot, a.folder, spoil=False)
        print(HEADER + "\n".join(lines))
        print(json.dumps(report, indent=1))
        return int(bool(report["differences"]))
    if not (tot and mge):
        print("skipping: CIVTOT_HOME and CIVMGE_HOME are both needed")
        return 0
    report, lines = measure(tot, mge)
    vectors = HEADER + "".join(x + "\n" for x in lines)
    text = json.dumps(report, indent=1) + "\n"
    print(text, end="")
    if a.write:
        REPORT.write_text(text)
        VECTORS.write_text(vectors)
    if a.check and (REPORT.read_text(), VECTORS.read_text()) != (text, vectors):
        print("differs from", REPORT)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
