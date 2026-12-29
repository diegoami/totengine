"""The installed TOTPP.dll beside the original program, for native probes of what it changes.

ToTPP (the Test of Time Patch Project, by TheNamelessOne) is a library the owner's `civ2.exe` loads; it writes calls to
its own routines over places of the original. Here the library is mapped where it was linked to lie, and its own
installers write their patches into the unpatched `civ2.bak` that a probe already runs. The rows of `@COSMIC2` come from
the probe: the library's look-up is answered with them. Nothing of the library is kept in the repository.
"""

import hashlib
import struct
from pathlib import Path

BASE = 0x10000000
SHA256 = 'f92c67b1c3e232330fa093328713970f88ca65011a68215da8394bbf12c9e5a3'  # 0.18.4
CONFIG, STACK_TOP, STUB = 0x10090000, 0x10098000, 0x10099000
VIRTUAL_PROTECT = 0x10025058
MEMMOVE, MEMSET = 0x100237AC, 0x100237A0
LOG, ON_RULES, LOOK_UP = 0x10003A48, 0x1001872B, 0x10004A9C
LOOK_UP_ALL, LOOK_UP_SOME, TO_SCRIPTS = 0x10004B0F, 0x10004AB5, 0x10007262

STACK_KILLS = 0x1001AAD2
CITY_POPULATION = 0x10003DFE
DEFENCE = 0x10004CD9
MOVEMENT = 0x100180C7
CARRY_OVER = 0x100169B3
WORKSHOP = 0x10013DE2
TRADE = 0x1001DC84
RUSH_BUY = 0x10003C45
IMPASSABLE_AIR = 0x10005CFF
AI_TWEAKS = 0x1000221F
# Sixteen kinds of ground: its start-up puts down where the original's tables lie, the patch moves them.
GROUNDS_BEGIN, GROUNDS = 0x10001267, 0x1001C93C
GROUND_COUNTS, GROUND_TABLE = 0x10037428, 0x1003CFC0
# More than 100 advances. As with the grounds its start-up comes first. Its tables: 32 bytes of known advances a civ, who found one first, who knows it, 20 bytes of rules each.
TECHS_BEGIN, TECHS = 0x10001239, 0x1001AD7B
SPRINTF, ON_NEW_GAME, ON_SAVE = 0x1001B7B4, 0x100061EF, 0x100187BC
TECH_COUNT, TECHS_KNOWN, TECH_FINDERS, TECH_KNOWERS = 0x100373C8, 0x10039280, 0x10039380, 0x10039480
TECH_RULES = 0x10039580
# What it mends without being asked.
TAKE_TECHNOLOGY, PIKEMEN, MODIFY_REPUTATION = 0x1001AC35, 0x1001676A, 0x10013EAA
GLOBAL_WARMING, WORKING_TILES, SHIP_DISBAND = 0x10005928, 0x10004860, 0x1001A110


def read(home):
    library = (Path(home) / 'TOTPP.dll').read_bytes()
    if hashlib.sha256(library).hexdigest() != SHA256:
        raise SystemExit('another TOTPP.dll than the one these addresses were read in')
    return library


class Library:
    """Maps the library into `o`'s machine (an `Original` of the probes) and runs `installers`."""

    def __init__(self, o, library, installers):
        from unicorn import UC_HOOK_CODE
        self.o, self.rows, self.asked, self.readers = o, {}, [], []
        cpu = o.cpu
        cpu.mem_map(BASE, 0x100000)
        pe = struct.unpack_from('<I', library, 0x3C)[0]
        count, optional = struct.unpack_from('<H', library, pe + 6)[0], struct.unpack_from('<H', library, pe + 20)[0]
        for i in range(count):
            _, address, size, raw = struct.unpack_from('<IIII', library, pe + 24 + optional + 40 * i + 8)
            cpu.mem_write(BASE + address, library[raw:raw + size])
        # VirtualProtect(address, size, protection, old): everything may be written here.
        cpu.mem_write(STUB, b'\x31\xc0\x40\xc2\x10\x00')
        cpu.mem_write(VIRTUAL_PROTECT, struct.pack('<I', STUB))
        for address, answer in ((MEMMOVE, self._memmove), (MEMSET, self._memset), (LOG, self._log),
                                (ON_RULES, self._on_rules), (LOOK_UP, self._look_up),
                                (LOOK_UP_ALL, self._look_up_all), (LOOK_UP_SOME, self._look_up_some), (TO_SCRIPTS, self._log),
                                (SPRINTF, self._sprintf), (ON_NEW_GAME, self._log), (ON_SAVE, self._log)):
            cpu.hook_add(UC_HOOK_CODE, answer, begin=address, end=address)
        cpu.mem_write(CONFIG, struct.pack('<I', 1) * 256)  # every switch of TOTPP.ini on
        for installer in installers:
            assert self.call(installer, CONFIG) == 1, hex(installer)
        cpu.ctl_flush_tb()

    def call(self, address, *args):
        cpu, o = self.o.cpu, self.o
        esp = STACK_TOP - 4 * len(args) - 4
        cpu.mem_write(esp, struct.pack(f'<{len(args) + 1}I', STUB + 0x10, *args))
        cpu.reg_write(o.sp, esp)
        cpu.emu_start(address, STUB + 0x10, count=100000)
        assert cpu.reg_read(o.ip) == STUB + 0x10, hex(cpu.reg_read(o.ip))
        return cpu.reg_read(o.ax)

    def more_grounds(self, rows, grounds):
        """The first map's `@TERRAIN` with up to sixteen grounds, as many rows for each resource. They lie as the original's."""
        cpu = self.o.cpu
        cpu.mem_write(GROUND_COUNTS, struct.pack('<4i', *[grounds] * 4))
        for i, row in enumerate(rows[:3 * grounds]):
            for offset, field in ((4, 1), (5, 2), (6, 3), (7, 4), (8, 5), (12, 7), (13, 11)):
                if field < len(row) and row[field].lstrip('-').isdigit():
                    cpu.mem_write(GROUND_TABLE + 24 * i + 4 + offset, bytes([int(row[field]) & 255]))

    def rules(self, **rows):
        """The rows of `@COSMIC2` from here on; what the library reads once with a Rules file it reads now."""
        self.rows = rows
        for reader in self.readers:
            self.call(reader)

    def _arguments(self, cpu, count):
        return struct.unpack(f'<{count}I', cpu.mem_read(cpu.reg_read(self.o.sp) + 4, 4 * count))

    def _return(self, cpu, value):
        esp = cpu.reg_read(self.o.sp)
        cpu.reg_write(self.o.ax, value & 0xFFFFFFFF)
        cpu.reg_write(self.o.ip, struct.unpack('<I', cpu.mem_read(esp, 4))[0])
        cpu.reg_write(self.o.sp, esp + 4)

    def _memmove(self, cpu, *_):
        to, source, size = self._arguments(cpu, 3)
        cpu.mem_write(to, bytes(cpu.mem_read(source, size)))
        self._return(cpu, to)

    def _memset(self, cpu, *_):
        to, value, size = self._arguments(cpu, 3)
        cpu.mem_write(to, bytes([value & 255]) * size)
        self._return(cpu, to)

    def _log(self, cpu, *_):
        self._return(cpu, 0)

    def _on_rules(self, cpu, *_):
        self.readers.append(self._arguments(cpu, 1)[0])
        self._return(cpu, 0)

    def _sprintf(self, cpu, *_):
        """Only the names of the further advances are printed: `X%X`."""
        to, form, number = self._arguments(cpu, 3)
        assert bytes(cpu.mem_read(form, 4)) == b'X%X\0'
        cpu.mem_write(to, b'X%X\0' % number)
        self._return(cpu, 0)

    def _look_up_all(self, cpu, *_):
        """All values of a row, each held between two bounds: how many there are, -1 without the row."""
        key, to, count, default, low, high = struct.unpack('<IIIiii', cpu.mem_read(cpu.reg_read(self.o.sp) + 4, 24))
        name = bytes(cpu.mem_read(key, 40)).split(b'\0')[0].decode('latin1')
        self.asked.append(name)
        row = self.rows.get(name)
        values = [*(row or ())][:count]
        values += [default] * (count - len(values))
        cpu.mem_write(to, struct.pack(f'<{count}i', *(min(max(v, low), high) for v in values)))
        self._return(cpu, -1 if row is None else min(len(row), count))

    def _look_up_some(self, cpu, *_):
        """The values a row has, and nothing written for those it has not."""
        key, to, count = self._arguments(cpu, 3)
        name = bytes(cpu.mem_read(key, 40)).split(b'\0')[0].decode('latin1')
        self.asked.append(name)
        row = self.rows.get(name)
        values = [*(row or ())][:count]
        cpu.mem_write(to, struct.pack(f'<{len(values)}i', *values))
        self._return(cpu, -1 if row is None else len(values))

    def _look_up(self, cpu, *_):
        key, default = self._arguments(cpu, 2)
        name = bytes(cpu.mem_read(key, 40)).split(b'\0')[0].decode('latin1')
        self.asked.append(name)
        value = self.rows.get(name, default)
        self._return(cpu, value[0] if isinstance(value, tuple) else value)
