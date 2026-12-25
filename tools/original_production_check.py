#!/usr/bin/env python3
"""The original computer player's production chooser, cut into parts and read score by score (#119, track X slice 1).

`0x47e26b(city, best_unit, best_improvement)` of the unpatched ToT 1.1 `civ2.bak` answers what a city should build. This
probe is the map's evidence (docs/evidence/original-production.md); no Rust is involved yet. It

  1. reads the routine's control flow and the life of every local (static), and from them what each part of the cut
     PARTS may take from the parts before it;
  2. runs the whole routine in a context and records the score of every candidate, the running best, the changes the
     routine makes to the world, the draws, and which way every branch went;
  3. runs the same context again part by part. Every top-level part is an emulation of its own, on a new stack filled
     with noise that holds the declared locals and nothing else; the inner cuts of the four candidate loops overwrite
     every other local and register on the way. Scores, answer, memory and draws must be those of the whole routine.

The message window of the airlift (0x41b190) is recorded and not shown; track P's contexts
supply rand() as that probe does. Nothing else is replaced. One read of the original lies
outside its table (0x483acf, "the stray byte"); it is recorded, supplied to the part that reads it, and every whole run
is repeated on another stack filling to see whether it matters.

  python3 tools/original_production_check.py --map                     # static: the parts and their locals
  python3 tools/original_production_check.py --out DIR                 # everything; writes the evidence files to DIR
  python3 tools/original_production_check.py --check docs/evidence     # everything, compared with the stored files

Needs CIVTOT_HOME, unicorn and capstone. No game asset is written: scores, choices and counts only.
"""
import argparse
import collections
import hashlib
import json
import multiprocessing
import os
from pathlib import Path
import random
import struct
import sys

import capstone
import unicorn
from capstone import x86
from unicorn import x86_const as ux

import edition_pair_check as pairing
import edition_switch_check as switch
import edition_world_check as worlds

CHOOSER, WRAPPER, END = 0x47e26b, 0x434d81, 0x4862fd
FRAME, SAVED = 0x428, 12                          # `sub esp`, then ebx, esi, edi
DATA, LIMIT = 0x5c5000, 0x800000                  # .rdata to the end of what the saved worlds use
STACK, SENTINEL, SCRATCH = switch.STACK, switch.SENTINEL, pairing.SCRATCH
RAND, RAND_STATE, OWN_RANDOM, OWN_STATE = 0x5b11d0, 0x5e2590, 0x554a43, 0x5dd53c
NOTICE = 0x41b190                                 # shows a message window: recorded, answers 0
STRAY = 0x483acf                                  # mov dl,[ebp+eax-0xf4]; eax is minus the city's production
OUT_UNIT, OUT_BUILDING = SCRATCH + 0x100, SCRATCH + 0x104

# The cut. Top-level parts follow each other; no loop spans two of them.
PARTS = [('situation', 0x47e26b), ('ring', 0x47e704), ('census', 0x47eb86), ('room', 0x47f34b), ('early', 0x47f64f),
         ('defence', 0x47f8d7), ('sales', 0x47fc61), ('airlift', 0x47fe19), ('transporter', 0x480561),
         ('improvements', 0x480c63), ('preferences', 0x48286c), ('wonders', 0x482928), ('envoys', 0x483ef0),
         ('units', 0x484a01), ('choice', 0x485fba)]
# Inside the four candidate loops: the body after eligibility, and the seams a port can use. (part, seam, address)
SEAMS = [('improvements', 'item', 0x480ce4), ('improvements', 'weigh', 0x48276f),
         ('wonders', 'item', 0x482abe), ('wonders', 'table', 0x482e45), ('wonders', 'weigh', 0x4839ae),
         ('envoys', 'item', 0x483f9c), ('envoys', 'weigh', 0x48492f),
         ('units', 'item', 0x484ab7), ('units', 'count', 0x484f3b), ('units', 'adjust', 0x4853f1),
         ('units', 'settlers', 0x48566c), ('units', 'price', 0x485aa5), ('units', 'finish', 0x485be9),
         ('units', 'keep', 0x485f02)]
# Arrays in the frame, and where the routine clears them.
ARRAYS = {0x3f8: (320, 0x47eb86), 0x268: (320, 0x47eb86), 0xcc: (28, 0x47e61d)}
# Where a candidate is asked, its own points stand, and its weighed score stands: kind -> (item local, addresses).
ASKED = {0x480ce4: ('I', 0x290), 0x482abe: ('W', 0x290), 0x483f9c: ('E', 0xf8), 0x484ab7: ('U', 0xf8)}
POINTS = {0x48276f: ('I', 0x290, 0x18), 0x483af4: ('W', 0x290, 0x18), 0x48492f: ('E', 0xf8, 0x18),
          0x4853f1: ('U', 0xf8, 0x18)}
SCORE = {0x48282a: ('I', 0x290, 0x18), 0x483e4a: ('W', 0x290, 0x18), 0x4849c3: ('E', 0xf8, 0x18),
         0x485f02: ('U', 0xf8, 0x18)}
BEST = {'choice': 0x58, 'score': 0x2c, 'building': 0x2a0, 'building_score': 0x1c, 'unit': 0x28c, 'unit_score': 0x2b8}
SLOTS = {'ground_defense': (1, (24,)), 'ground_shields': (1, (24,)), 'ground_trade': (1, (24,)), 'ai_random': (4, (4,))}


def s32(v):
    return switch.s32(v)


# --- static: control flow and the life of the locals ---------------------------------------------------------------
class Listing:
    """The routine's instructions, successors, branches, and which locals are alive where."""

    def __init__(self, native):
        self.native = native
        self.code = {i.address: i for i in native.function(CHOOSER)}
        self.order = sorted(self.code)
        self.next, self.branches, self.switches = {}, {}, {}
        for a, i in self.code.items():
            after = a + i.size
            if i.mnemonic == 'ret':
                self.next[a] = []
            elif i.group(capstone.CS_GRP_JUMP):
                op = i.operands[0]
                if op.type == x86.X86_OP_IMM:
                    to = [op.imm & 0xffffffff]
                    if i.mnemonic != 'jmp':
                        self.branches[a] = (after, to[0])
                        to.append(after)
                else:
                    to, table = [], op.mem.disp & 0xffffffff
                    while CHOOSER <= native.u32(table) < END:
                        to.append(native.u32(table))
                        table += 4
                    self.switches[a] = sorted(set(to))
                self.next[a] = to
            else:
                self.next[a] = [after]
        self._live()

    @staticmethod
    def whole(name):
        return {'al': 'eax', 'ah': 'eax', 'ax': 'eax', 'bl': 'ebx', 'bh': 'ebx', 'bx': 'ebx', 'cl': 'ecx', 'ch': 'ecx',
                'cx': 'ecx', 'dl': 'edx', 'dh': 'edx', 'dx': 'edx'}.get(name, name)

    def access(self, i):
        """(bytes of the frame and registers read, those surely written, those perhaps written)."""
        read, written, perhaps = set(), set(), set()
        for op in i.operands:
            if op.type != x86.X86_OP_MEM:
                continue
            base = i.reg_name(op.mem.base) if op.mem.base else ''
            index = i.reg_name(op.mem.index) if op.mem.index else ''
            if 'ebp' not in (base, index):
                continue
            if i.mnemonic == 'lea':
                raise AssertionError('a local\'s address is taken at 0x%x' % i.address)
            at = op.mem.disp
            if at > 0:
                continue                                        # an argument
            if base and index:                                  # an array: read whole, never surely written
                starts = [k for k, (size, _c) in ARRAYS.items() if -k <= at < -k + size] or [0xcc]
                cells = set(range(-starts[0], -starts[0] + ARRAYS[starts[0]][0]))
                if op.access & capstone.CS_AC_WRITE:
                    perhaps |= cells
            else:
                cells = set(range(at, at + op.size))
                if op.access & capstone.CS_AC_WRITE:
                    written |= cells
            if op.access & capstone.CS_AC_READ:
                read |= cells
        used, changed = i.regs_access()
        same = len(i.operands) == 2 and i.operands[0].type == i.operands[1].type == x86.X86_OP_REG and \
            i.operands[0].reg == i.operands[1].reg
        general = {'eax', 'ebx', 'ecx', 'edx', 'esi', 'edi'}
        saves = i.mnemonic in ('push', 'pop') and i.op_str in ('ebx', 'esi', 'edi')
        if not saves and not (same and i.mnemonic in ('xor', 'sbb')):
            read |= {self.whole(i.reg_name(r)) for r in used} & general
        # `mov cl,m; shl edx,cl` reads only what it wrote, so a part of a register counts as written.
        written |= {'eax', 'ecx', 'edx'} if i.mnemonic == 'call' else \
            {self.whole(i.reg_name(r)) for r in changed} & general
        return read, written, perhaps

    def _live(self):
        self.reads, self.writes, self.perhaps = {}, {}, {}
        for a, i in self.code.items():
            self.reads[a], self.writes[a], self.perhaps[a] = self.access(i)
            for start, (size, cleared) in ARRAYS.items():
                if a == cleared:                                # the clearing loop writes the whole array
                    self.writes[a] = self.writes[a] | set(range(-start, -start + size))
        self.live = {a: set() for a in self.code}
        changing = True
        while changing:
            changing = False
            for a in reversed(self.order):
                after = set().union(*(self.live[s] for s in self.next[a])) if self.next[a] else set()
                now = self.reads[a] | (after - self.writes[a])
                if now != self.live[a]:
                    self.live[a], changing = now, True

    def assigned(self):
        """The bytes of the frame that some earlier instruction has surely or perhaps written, at every address."""
        everything = set(range(-FRAME, 0))
        sure = {a: set(everything) for a in self.code}
        sure[CHOOSER] = set()
        before = collections.defaultdict(list)
        for a, to in self.next.items():
            for b in to:
                before[b].append(a)
        changing = True
        while changing:
            changing = False
            for a in self.order[1:]:
                now = set.intersection(*(sure[b] | {c for c in self.writes[b] if isinstance(c, int)} for b in before[a]))
                if now != sure[a]:
                    sure[a], changing = now, True
        return sure

    def carried(self, address):
        """The declared locals at a cut, as (offset below ebp, size)."""
        cells = {c for c in self.live[address] if isinstance(c, int)}
        registers = {c for c in self.live[address] if not isinstance(c, int)}
        assert not registers, 'registers cross the cut at 0x%x: %s' % (address, registers)
        cells -= set(range(-4, 0)) if address <= 0x482928 else set()   # the best wonder's points: only read after one is kept
        out = []
        for start, (size, _c) in ARRAYS.items():
            whole = set(range(-start, -start + size))
            if whole & cells:
                out.append((start, size))
                cells -= whole
        while cells:
            low = min(cells)
            out.append((-low, 4))
            cells -= set(range(low, low + 4))
        return sorted(out, reverse=True)

    def between(self, start, stop):
        return [self.code[a] for a in self.order if start <= a < stop]

    def describe(self):
        bounds = [a for _n, a in PARTS[1:]] + [END]
        rows = []
        for (name, start), stop in zip(PARTS, bounds):
            code = self.between(start, stop)
            leaves = sorted({t for i in code for t in self.next[i.address] if not start <= t < stop})
            calls = collections.Counter('0x%x' % self.native.thunk(i.operands[0].imm & 0xffffffff)
                                        for i in code if i.mnemonic == 'call')
            cells, changed = set(), set()
            for i in code:
                for op in i.operands:
                    if op.type == x86.X86_OP_MEM and DATA <= op.mem.disp & 0xffffffff < LIMIT:
                        cells.add('0x%x' % (op.mem.disp & 0xffffffff))
                        if op.access & capstone.CS_AC_WRITE:
                            changed.add('0x%x' % (op.mem.disp & 0xffffffff))
            carried = self.carried(start)
            used = [k for k, size in carried if any(set(range(-k, -k + size)) & self.reads[i.address] for i in code)]
            written = {c for i in code for c in self.writes[i.address] | self.perhaps[i.address] if isinstance(c, int)}
            later = set().union(*(set(c for k, size in self.carried(t) for c in range(-k, -k + size))
                                  for t in leaves if t in self.live and not self._registers(t))) if leaves else set()
            made = sorted({-(c - c % 4) if not self._array(c) else self._array(c) for c in written & later}, reverse=True)
            rows.append({
                'part': name, 'start': '0x%x' % start, 'stop': '0x%x' % stop, 'instructions': len(code),
                'branches': sum(i.address in self.branches for i in code),
                'leaves_to': ['0x%x' % t for t in leaves], 'callees': dict(sorted(calls.items())),
                'locals_alive_at_entry': ['-0x%x' % k for k, _s in carried], 'locals_read_here': ['-0x%x' % k for k in used],
                'locals_handed_on': ['-0x%x' % k for k in made],
                'globals_read_here': sorted(cells), 'globals_written_here': sorted(changed)})
        return rows

    def _registers(self, address):
        return any(not isinstance(c, int) for c in self.live[address])

    @staticmethod
    def _array(cell):
        return next((k for k, (size, _c) in ARRAYS.items() if -k <= cell < -k + size), None)

    def seams(self):
        order = sorted([a for _p, _s, a in SEAMS] + [a for _n, a in PARTS] + [END])
        return [{'part': p, 'seam': s, 'start': '0x%x' % a,
                 'locals_alive': ['-0x%x' % k for k, _size in self.carried(a)],
                 'instructions': len(self.between(a, order[order.index(a) + 1]))} for p, s, a in SEAMS]

    def stray(self):
        """For each production value, the local whose byte 0x483acf reads, and whether it always has a value."""
        sure = self.assigned()[STRAY]
        ever = set().union(*self.writes.values(), *self.perhaps.values())
        out = []
        for item in range(-39, 80):
            cell = -0xf4 - item
            out.append((item, -cell, 'always' if cell in sure else 'on some paths' if cell in ever else 'never'))
        return out


# --- running -------------------------------------------------------------------------------------------------------
class Machine:
    """One mapped civ2.bak with this probe's hooks, installed once."""

    def __init__(self):
        self.native = n = pairing.Native(os.path.join(os.environ['CIVTOT_HOME'], 'civ2.bak'), 'tot')
        self.uc = n.uc
        self.listing = Listing(n)
        self.uc.mem_map(n.base + n.size, LIMIT - n.base - n.size)
        n.freeze()                                              # before anything runs: `reset` would freeze what it finds
        self.pristine = bytes(self.uc.mem_read(DATA, LIMIT - DATA))
        self.tops = {a: name for name, a in PARTS}
        self.inner = {a for _p, _s, a in SEAMS}
        self.carry = {a: self.listing.carried(a) for a in [*self.tops, *self.inner]}
        self.mode, self.errors = 'off', []
        self._terminators = {}
        hook = self.uc.hook_add
        hook(unicorn.UC_HOOK_BLOCK, self._block, None, CHOOSER, END - 1)
        for a in {*self.tops, *self.inner, *ASKED, *POINTS, *SCORE, STRAY}:
            hook(unicorn.UC_HOOK_CODE, self._code, None, a, a)
        for a in (RAND, OWN_RANDOM, NOTICE):
            hook(unicorn.UC_HOOK_CODE, self._draw, None, a, a)
        hook(unicorn.UC_HOOK_MEM_UNMAPPED, self._unmapped)
        hook(unicorn.UC_HOOK_MEM_READ | unicorn.UC_HOOK_MEM_WRITE, self._null, None, 4, 0xfff)
        self.spy = None                                         # {(address, size)} written, when asked for
        hook(unicorn.UC_HOOK_MEM_WRITE, self._wrote, None, DATA, LIMIT - 1)
        hook(unicorn.UC_HOOK_MEM_WRITE, self._wrote, None, SCRATCH, SCRATCH + pairing.SCRATCH_SIZE - 1)
        self.uc.ctl_flush_tb()                                  # a block translated before a hook would run without it

    # hooks
    def _wrote(self, _uc, _access, address, size, _value, _data):
        if self.spy is not None:
            self.spy.add((self.part, address, size))

    def _unmapped(self, _uc, _access, address, size, _value, _data):
        self.errors.append('unmapped access of %d at 0x%x' % (size, address))
        return False

    def _null(self, uc, _access, address, size, _value, _data):
        self.errors.append('null page access of %d at 0x%x' % (size, address))
        uc.emu_stop()

    def _terminator(self, start):
        """The first control transfer at or after `start`: (address, (fall through, target)) or a switch, or nothing."""
        if start not in self._terminators:
            a, found = start, None
            while a in self.listing.code:
                i = self.listing.code[a]
                if a in self.listing.branches:
                    found = (a, self.listing.branches[a])
                    break
                if a in self.listing.switches:
                    found = (a, None)
                    break
                if i.mnemonic in ('call', 'ret') or i.group(capstone.CS_GRP_JUMP):
                    break
                a += i.size
            self._terminators[start] = found
        return self._terminators[start]

    def _block(self, _uc, address, _size, _data):
        if self.mode != 'whole':
            return
        if self.from_block is not None:
            last = self._terminator(self.from_block)
            if last:
                a, ways = last
                if ways is None or address in ways:
                    self.edges.add((a, address))
        self.from_block = address

    def _draw(self, uc, address, _size, _data):
        sp = uc.reg_read(ux.UC_X86_REG_ESP)
        self.draws.append((self.part, 'rand' if address == RAND else 'own' if address == OWN_RANDOM else
                           'notice 0x%x' % self.native.get(sp + 4, '<I')))
        if address == NOTICE or address == RAND and self.supply is not None:
            uc.reg_write(ux.UC_X86_REG_EAX, 0 if address == NOTICE else next(self.supply))
            uc.reg_write(ux.UC_X86_REG_ESP, sp + 4)
            uc.reg_write(ux.UC_X86_REG_EIP, struct.unpack('<I', uc.mem_read(sp, 4))[0])

    def local(self, offset):
        return struct.unpack('<i', self.uc.mem_read(self.ebp - offset, 4))[0]

    def _code(self, uc, a, _size, _data):
        try:
            self._at(uc, a)
        except Exception as error:                              # Unicorn would swallow it
            self.errors.append(repr(error))
            uc.emu_stop()

    def _at(self, uc, a):
        if a == CHOOSER:
            self.ebp = uc.reg_read(ux.UC_X86_REG_ESP) - 4       # after the `push ebp` that stands here
        if a in self.tops:
            self.part = self.tops[a]
            if self.mode == 'parts' and a != self.entered:
                self.stopped = a
                uc.emu_stop()
                return
            self.entered = None
            self.visited.append(self.part)
        if a in self.inner and self.mode == 'parts':
            old, new = bytes(uc.mem_read(self.ebp - FRAME, FRAME)), bytearray(self.noise.randbytes(FRAME))
            for start, size in self.carry[a]:
                new[FRAME - start:FRAME - start + size] = old[FRAME - start:FRAME - start + size]
            uc.mem_write(self.ebp - FRAME, bytes(new))
            for r in (ux.UC_X86_REG_EAX, ux.UC_X86_REG_EBX, ux.UC_X86_REG_ECX, ux.UC_X86_REG_EDX, ux.UC_X86_REG_ESI,
                      ux.UC_X86_REG_EDI):
                uc.reg_write(r, self.noise.getrandbits(32))
        if a in ASKED:
            kind, item = ASKED[a]
            self.scores.append([kind, self.local(item), None, None])
        if a in POINTS:
            kind, item, value = POINTS[a]
            assert self.scores[-1][:2] == [kind, self.local(item)]
            self.scores[-1][2] = self.local(value)
        if a in SCORE:
            kind, item, value = SCORE[a]
            assert self.scores[-1][:2] == [kind, self.local(item)]
            self.scores[-1][3] = self.local(value)
        if a == STRAY:
            item = -s32(uc.reg_read(ux.UC_X86_REG_EAX))
            if item > -40:
                cell = self.ebp - 0xf4 - item
                if self.supplied is not None:                   # track P's second phase: the byte answered 0
                    uc.reg_write(ux.UC_X86_REG_EDX, uc.reg_read(ux.UC_X86_REG_EDX) & ~0xff)
                    uc.reg_write(ux.UC_X86_REG_EIP, a + 7)
                elif self.mode == 'parts':
                    uc.reg_write(ux.UC_X86_REG_EDX, uc.reg_read(ux.UC_X86_REG_EDX) & ~0xff | next(self.bytes_given))
                    uc.reg_write(ux.UC_X86_REG_EIP, a + 7)
                else:
                    self.stray.append((item, uc.mem_read(cell, 1)[0]))
        if a == PARTS[-1][1] and self.mode != 'off':
            self.best = {k: self.local(v) for k, v in BEST.items()}

    # one context
    def build(self, state, raw=()):
        """An authored world over the image as it loads; nothing of an earlier context remains."""
        self.uc.mem_write(DATA, self.pristine)
        self.world.load(self.native, state)
        for address, fmt, value in raw:
            self.uc.mem_write(address, struct.pack('<' + fmt, value))
        return self.memory()

    def restore(self, memory):
        self.uc.mem_write(DATA, memory[0])
        self.uc.mem_write(SCRATCH, memory[1])

    def memory(self):
        return bytes(self.uc.mem_read(DATA, LIMIT - DATA)), bytes(self.uc.mem_read(SCRATCH, pairing.SCRATCH_SIZE))

    def _begin(self, fill, args, mode, supply, supplied):
        self.mode, self.errors, self.scores, self.stray, self.draws = mode, [], [], [], []
        self.visited, self.best, self.part, self.supply, self.supplied = [], None, 'situation', supply, supplied
        self.from_block, self.edges, self.entered, self.stopped = None, set(), CHOOSER, None
        self.args = [a & 0xffffffff for a in args]
        self._stack(fill)

    def _stack(self, fill):
        self.uc.mem_write(STACK, fill)
        self.esp = STACK + 0x18000 - 16
        self.uc.mem_write(self.esp, struct.pack('<4I', SENTINEL, *self.args, *[0] * (3 - len(self.args))))
        self.ebp = self.esp - 4

    def _go(self, start):
        try:
            self.uc.emu_start(start, SENTINEL, timeout=120_000_000)   # a `count` would step every instruction
        except unicorn.UcError as error:
            self.errors.append('%s at 0x%x' % (error, self.uc.reg_read(ux.UC_X86_REG_EIP)))
        at = self.uc.reg_read(ux.UC_X86_REG_EIP)
        if self.errors or at not in (SENTINEL, self.stopped):
            raise RuntimeError('0x%x: %s (at 0x%x, %s, called from %s)' % (start, self.errors, at, self.part,
                                                                         self.native.callers()))

    def _result(self):
        return {'answer': s32(self.uc.reg_read(ux.UC_X86_REG_EAX)), 'scores': self.scores, 'best': self.best,
                'draws': self.draws, 'visited': self.visited}

    def whole(self, memory, args, fill=bytes(0x20000), supply=None, supplied=None, routine=CHOOSER):
        self.restore(memory)
        self._begin(fill, args, 'whole', supply, supplied)
        self.uc.reg_write(ux.UC_X86_REG_ESP, self.esp)
        self.uc.reg_write(ux.UC_X86_REG_EBP, STACK + 0x1f000)
        self._go(routine)
        out = self._result()
        out['after'] = self.memory()
        out['stray'], out['edges'] = self.stray, self.edges
        return out

    def parts(self, memory, args, stray, seed, supply=None, supplied=None):
        """Part after part, each an emulation of its own on a new stack of noise."""
        self.noise = random.Random('noise %s' % (seed,))
        self.restore(memory)
        self._begin(self.noise.randbytes(0x20000), args, 'parts', supply, supplied)
        self.bytes_given = iter([b for _i, b in stray])
        start, runs = CHOOSER, 0
        self.uc.reg_write(ux.UC_X86_REG_ESP, self.esp)
        while True:
            self.stopped, self.entered = None, start
            self._go(start)
            runs += 1
            if self.stopped is None:
                break
            start = self.stopped
            old = bytes(self.uc.mem_read(self.ebp - FRAME, FRAME))
            held = self.memory()
            self._stack(self.noise.randbytes(0x20000))
            self.restore(held)
            for at, size in self.carry[start]:
                self.uc.mem_write(self.ebp - at, old[FRAME - at:FRAME - at + size])
            self.uc.mem_write(self.ebp, struct.pack('<I', 0))   # the caller's ebp, not used here
            self.uc.reg_write(ux.UC_X86_REG_EBP, self.ebp)
            self.uc.reg_write(ux.UC_X86_REG_ESP, self.ebp - FRAME - SAVED)
            for r in (ux.UC_X86_REG_EAX, ux.UC_X86_REG_EBX, ux.UC_X86_REG_ECX, ux.UC_X86_REG_EDX, ux.UC_X86_REG_ESI,
                      ux.UC_X86_REG_EDI):
                self.uc.reg_write(r, self.noise.getrandbits(32))
        out = self._result()
        out['after'], out['runs'] = self.memory(), runs
        assert next(self.bytes_given, None) is None, 'a stray byte was not asked for again'
        return out


# --- contexts ------------------------------------------------------------------------------------------------------
class World(worlds.World):
    """tools/edition_world_check.py's world for ToT alone: sizes and strides come from ToT's own instructions."""

    def __init__(self, native):
        pair = pairing.Pair(native, native)
        for a, _b, depth in [*worlds.ROOTS, (CHOOSER, CHOOSER, 3)]:
            pair.learn(a, a, depth)
        self.pair = self.tot = native
        self.mge, self.where = None, {}
        for name, address in worlds.FIELDS.items():
            votes = pair.votes.get(address)
            size, strides = SLOTS[name] if name in SLOTS else max(votes, key=lambda k: (len(k[1][1]), votes[k]))[1]
            self.where[name] = {'tot': (address, size, strides)}
        self.advanced, self.maps, self.active_map = 0x5f4714, 0x6762e8, 0x6762f8


SAVES = {   # label of docs/evidence/ai-production-choices.txt: (file under CIVTOT_HOME, its SHA-256)
    'standard': ('Original/Ph_Auto2.SAV', '5a09001f4068503704ec7353092ea5cf1fbfa501240ace4b5779f98d47087eef'),
    'fallrome': ('FallRome/ROMFALL.scn', '394449e92f7b2d73fcfe6cd21e5d688213619dad6b4bad5f836fe0f79a942d07'),
    'std1-final_Ph_Auto.SAV': ('Original/Ph_Auto2.SAV', '5a09001f4068503704ec7353092ea5cf1fbfa501240ace4b5779f98d47087eef')}
ABSENT = {'std1-turn01.sav': 'f8a1345094d72336f6a956f854a037e29f7531abb9f85ae23d01839d7c8c871d',
          'std1-turn10.sav': '81b3f3e88c0a4972908b8c72dfae624da9c88a3ad59838f3c462c67a29df9457'}
CHOICES = Path(__file__).resolve().parent.parent / 'docs/evidence/ai-production-choices.txt'
AUTHORED, FRESH = 240, 360
SOUGHT = (1024, 1082, 1289, 1294, 1552, 1925, 1932)   # found among 1000 to 4199 for ways the first ones miss


def saved_jobs():
    jobs = {}
    for line in CHOICES.read_text().splitlines():
        if not line.startswith('#'):
            label, difficulty, city, native, _a, _b, nr, crt = line.split()
            jobs.setdefault((label, int(difficulty)), []).append((int(city), int(native), int(nr), int(crt)))
    return jobs


def saved_contexts(machine, label, difficulty):
    """The worlds of tools/ai_production_compare.py, with its seeds: (name, memory, arguments, expected)."""
    import ai_production_compare as old
    name, digest = SAVES[label]
    home = Path(os.environ['CIVTOT_HOME'])
    assert hashlib.sha256((home / name).read_bytes()).hexdigest() == digest, name
    if name not in machine.worlds:
        native, _provenance, _cities = old.load(home, machine.native.data, name)
        code = bytes(native.cpu.mem_read(0x401000, 0x1c2fde))
        assert code == machine.native.read(0x401000, 0x1c2fde), 'the saved worlds run other code'
        machine.worlds[name] = bytes(native.cpu.mem_read(DATA, LIMIT - DATA))
    base = bytearray(machine.worlds[name])
    base[0x607658 - DATA] = difficulty
    for a in (OWN_STATE, RAND_STATE):
        struct.pack_into('<I', base, a - DATA, 106)
    for city, native, nr, crt in saved_jobs()[label, difficulty]:
        yield '%s %d %d' % (label, difficulty, city), (bytes(base), bytes(pairing.SCRATCH_SIZE)), (city, 0, 0), \
            {'answer': native, 'own': nr, 'rand': crt}


def authored_contexts(machine, number):
    """Track P's worlds (tools/edition_ai_build_check.py), both phases."""
    import edition_ai_build_check as build
    import edition_combat_check as combat
    state = build.built_state(number)
    memory = machine.build(state)
    for city in range(len(state['cities'])):
        for supplied in (None, 0):
            yield ('world %d %d%s' % (number, city, '' if supplied is None else ' supplied'), memory,
                   (city, OUT_UNIT, OUT_BUILDING) if number % 2 else (city, 0, 0),
                   {'supply': lambda: combat.draws(number), 'supplied': supplied})


TOTALS = {   # what the last city recalculation left, and the chooser reads (static: every reader in 0x47e26b)
    'food': 0x653848, 'settler_food': 0x653888, 'settlers': 0x653858, 'shields': 0x65384c, 'support': 0x6537e8,
    'waste': 0x6537ec, 'trade_lost': 0x653800, 'trade': 0x653850, 'happy': 0x6537d0, 'unhappy': 0x653828,
    'aggressive': 0x653864, 'supported_units': 0x65388c, 'row': 0x6537fc}
RECALCULATE = 0x4c5268                            # (city, force); without force it compares 0x5d75b8 with itself and returns


def fresh_contexts(machine, number):
    """This probe's worlds. The totals are those the original computes, for the city asked or for another one."""
    yield from prepared_contexts(machine, number, *fresh_state(number))


def prepared_contexts(machine, number, state, raw):
    """Build a fresh synthetic world and run the real forced city recalculation."""
    base = machine.build(state, raw)
    for city, args, computed, given in state['asks']:
        machine.whole(base, (computed, 1), routine=RECALCULATE)
        for name, value in given.items():
            if callable(value):
                value = value({k: s32(machine.native.get(a)) for k, a in TOTALS.items()})
            machine.uc.mem_write(TOTALS.get(name, name), struct.pack('<i' if name in TOTALS else '<h', value))
        yield 'fresh %d %d' % (number, city), machine.memory(), args, {}


# Advances, improvements and types the routine names by number.
SPACE_FLIGHT = 76
SETTLERS, CARAVANS, ENVOYS = (0, 1), (48, 49), (46, 47)


def fresh_state(number):
    """An authored world meant to reach what the saves and track P's worlds do not. Numbers only, no game table."""
    rng = random.Random('original production %d' % number)
    pick, some = rng.choice, lambda p: rng.random() < p
    state = worlds.random_state(rng, cities=pick((3, 5, 7, 9)), units=pick((0, 6, 16, 32)))
    raw, world = [], state['world']
    race, crowded = some(0.45), some(0.2)
    humans = pick((2, 2, 2, 6, 0x82, 0))
    ranks = list(worlds.CIVS)
    rng.shuffle(ranks)
    world.update(humans=humans, living=0xff, difficulty=rng.randrange(6), turn=rng.randrange(1, 400), autoplay=1,
                 options=pick((0, 0x10, 0x10, 0x90)), game_flags=pick((0, 0, 1, 2, 4, 5)), top_rank=rng.randrange(1, 4),
                 best_human_rank=pick([c for c in range(1, 8) if humans >> c & 1] or [0]),
                 worst_human_rank=pick([c for c in range(1, 8) if humans >> c & 1] or [0]),
                 civ_by_rank=ranks, ai_random=rng.randrange(1, 1 << 31), current_civ=pick((1, 2, 3)))
    # roles by type number as a rules file would spread them, so that the types named by number can be candidates
    for kind, record in enumerate(state['types']):
        role = 4 if kind == 43 else 5 if kind in SETTLERS else 7 if kind in CARAVANS else 6 if kind in ENVOYS else \
            pick((1, 1, 0)) if kind < 15 else pick((0, 0, 1, 2, 3, 4, 0, 6)) if kind < 46 else pick((0, 1, 2, 3, 4))
        domain = 2 if role in (2, 4) else 1 if role == 3 or role < 2 and some(0.04) else 0
        plain = role in (5, 6, 7)
        attack = 0 if plain else pick((0, 0, 1, 2, 4, 8, 12, 99)) if kind > 2 else 1
        record.update(type_role=role, type_domain=domain, type_attack=attack, type_defense=0 if some(0.1) else 1 + kind % 6,
                      type_flags_high=pick((0, 0, 0, 1, 4, 0x40)), type_hold=4 if role == 4 else 0,
                      type_advance=-1 if some(0.35 if not crowded else 0.8) else pick((-2, rng.randrange(90))),
                      type_obsolete=pick((-1, -1, rng.randrange(90))), type_cost=1 + rng.randrange(12))
    state['improvements'] = [{'improvement_cost': 2 + rng.randrange(30), 'improvement_upkeep': rng.randrange(5),
                              'improvement_advance': -1 if some(0.5) else pick((-2, rng.randrange(90)))} for _ in range(67)]
    if some(0.2):                                 # dear or few candidates: scores above 500
        for row in state['improvements'][:35]:
            row['improvement_advance'] = row['improvement_advance'] if some(0.1) else -2
    if race:
        for item in (35, 36, 37):                 # MGE's numbers: ToT's 36 to 38
            state['improvements'][item]['improvement_advance'] = pick((-1, rng.randrange(90), rng.randrange(90)))
    world['wonder_city'] = [pick((-1, -1, -1, rng.randrange(len(state['cities'])), -2)) for _ in range(28)]
    if race:
        world['wonder_city'][25] = pick((-1, rng.randrange(len(state['cities']))))
    world['expires'] = [pick((-1, -1, rng.randrange(90))) for _ in range(28)]
    masks = [0] * 100
    learned = rng.random()
    for civ, record in enumerate(state['civs']):
        known = [a for a in range(100) if some(learned)]
        if race and some(0.7):
            known.append(SPACE_FLIGHT)
        record['advances'] = {b: sum(1 << a % 8 for a in set(known) if a // 8 == b) for b in range(13)}
        for a in known:
            masks[a] |= 1 << civ
        record.update(
            government=pick((0, 1, 1, 2, 3, 4, 5, 6)), gold=pick((0, 40, 300, 900, 3000)), civ_flags=pick((0, 2)),
            cities_total=pick((1, 3, 6, 9, 14, 30)), units_total=pick((3, 20, 90)) if some(0.97) else 0x200,
            region_policy={i: pick((0, 0, 1, 0x10, 0x11)) for i in range(4)},
            region_flags={i: rng.randrange(6) for i in range(4)},
            region_cities={i: pick((0, 0, 1, 2, 3, 6, 12)) for i in range(4)},
            region_size={i: rng.randrange(120) for i in range(4)}, region_trade={i: rng.randrange(9) for i in range(4)},
            region_military={i: rng.randrange(30) for i in range(4)}, region_attack={i: rng.randrange(40) for i in range(4)},
            military=rng.randrange(80), military_strength=pick((0, 0, 60)),
            goal_kind={g: pick((0xff, 1, 1, 3)) for g in range(16)},
            types_active={t: pick((0, 0, 0, 1, 2, 5)) for t in range(80)},
            types_queued={t: pick((0, 0, 0, 1, 2)) for t in range(80)},
            treaty={o: pick((0, 1, 2, 4, 6, 8, 0x2001, 0x2010, 0x2004, 0x2020, 0x10)) for o in worlds.CIVS})
        at = 0x5f68a0 + 3348 * civ
        raw += [(at + 0x18, 'B', len(known)), (at + 0x24, 'h', rng.randrange(-20, 60)), (at + 0x26, 'B', rng.randrange(9)),
                (at + 0x48, 'B', 100), (at + 0xad0, 'h', pick((0, 5, 12, 40))), (at + 0x1f, 'I', rng.getrandbits(32) & 0x03030303),
                (at + 0xafe, 'B', pick((0, 0, 0, 1, 2, 3)) if race else 0), (at + 0xb00, 'h', pick((0, 0, 200, 340)))]
        raw += [(at + 0xb06 + 2 * k, 'h', rng.randrange(20) if race and some(0.7) else 0) for k in range(6)]
        for g in range(16):                       # the plan notes' places
            raw += [(at + 0xc92 + 8 * g, 'h', rng.randrange(20) * 2), (at + 0xc94 + 8 * g, 'h', 2 * rng.randrange(12)),
                    (at + 0xc96 + 8 * g, 'h', 0)]
    world['knowledge'] = masks
    state['leaders'] = [{'trait_aggression': pick((-1, 0, 1)), 'trait_expansion': pick((-1, 0, 1)),
                         'trait_civilization': pick((-1, 0, 1))} for _ in worlds.CIVS]
    raw += [(0x6287e8 + g, 'B', rng.randrange(4)) for g in range(4)] + [(0x607782, 'B', pick((0, 0, 1, 2)))]
    raw += [(0x5f4714 + 40 * t, 'B', 0xff if some(0.9) else rng.randrange(256)) for t in range(80)]
    raw += [(0x5f4713 + 40 * t, 'b', pick((-1, -2, -2))) for t in range(62, 80)]
    raw += [(0x5f4700 + 40 * t + 0x12, 'b', pick((0, 1, 4))) for t in range(62, 80)]
    raw += [(0x5f6686 + 8 * 35, 'b', pick((-1, -2))), (0x5f6684 + 8 * 35, 'B', 12)]
    raw += [(0x61bca8 + 40 * m, 'h', rng.randrange(400)) for m in range(64)]
    raw += [(0x61bcac + 40 * m, 'h', pick((1, 20, 60, 200))) for m in range(64)]
    raw += [(RAND_STATE, 'I', rng.getrandbits(31)), (0x659248, 'i', -1)]      # and no city window is open
    if some(0.3):                                 # the owner's list of preferred improvements, and defence first
        items = [rng.randrange(1, 40) for _ in range(rng.randrange(1, 6))]
        raw += [(0x5d5664, 'I', len(items)), (0x5d5668, 'I', rng.randrange(2))]
        raw += [(0x6289e0 + 4 * k, 'I', item) for k, item in enumerate(items)]
    barbarian = rng.randrange(len(state['cities'])) if some(0.15) else None
    for i, city in enumerate(state['cities']):
        if i == barbarian:
            city['owner'] = 0
        want = pick(('unit', 'improvement', 'improvement', 'wonder', 'wonder', 'part'))
        city['production'] = {'unit': rng.randrange(62), 'improvement': -rng.randrange(1, 36), 'part': -rng.randrange(36, 39),
                              'wonder': -rng.randrange(39, 67)}[want]
        if want in ('wonder', 'part') and city['production'] <= -39:
            city['production'] -= 1               # ToT's numbers: wonders from 40
        city['shield_box'] = pick((0, 20, 60, 150, 400))
        city['size'] = pick((1, 2, 3, 5, 8, 12, 16, 21))
        flags = 0
        for bit, chance in ((0, .12), (14, .25), (15, .3), (1, .1), (4, .25), (5, .15), (6, .4), (7, .5), (8, .1), (12, .3), (13, .15),
                            (11, .4), (16, .1), (18, .2), (19, .5), (21, .5), (24, .3), (25, .3), (29, .1)):
            flags |= some(chance) << bit
        city['city_flags'] = flags
        # `city_flags` is a dword at +6: byte +7 is its second, +8 its third, +9 its fourth
        city['routes'] = rng.randrange(4)
        built = city['buildings']
        for bit, chance in ((1, .15), (2, .4), (3, .4), (4, .4), (5, .4), (8, .3), (11, .4), (15, .4), (16, .4), (26, .3),
                            (32, .45), (33, .4), (34, .3), (35, .3)):
            built[bit // 8] = built[bit // 8] & ~(1 << bit % 8) | some(chance) << bit % 8
    asks = []
    for i, city in enumerate(state['cities']):
        ask = humans >> city['owner'] & 1 or some(0.3)
        given = {}
        if some(0.4):                             # a food surplus at the edges of the rules
            eats = -city['size'] * worlds.COSMIC[2]
            edge = pick((-3, 0, 0, 0, 1, 2, 3))
            given['food'] = lambda t, eats=eats, edge=edge: edge - eats + t['settlers'] * t['settler_food']
        if some(0.3):
            given['settlers'] = pick((0, 0, 1, 2, 3))
        if some(0.4):
            given['happy'], given['unhappy'] = rng.randrange(6), rng.randrange(6)
        if some(0.3):
            given['waste'], given['aggressive'] = rng.randrange(8), rng.randrange(4)
        if some(0.3):
            given['shields'], given['support'] = pick((0, 1, 3, 8, 20, 60)), rng.randrange(12)
        if some(0.5):                             # the best production of the civ's cities, against this one's
            given[0x5f7370 + 3348 * city['owner']] = lambda t, k=pick((0, 0, 2, 3)), d=rng.randrange(9): \
                (2 * t['shields'] - t['support']) * k + d if k else 2 * t['shields'] - t['support']
        computed = i if some(0.75) else rng.randrange(len(state['cities']))
        asks.append((i, (i, OUT_UNIT, OUT_BUILDING) if ask else (i, 0, pick((0, 0, 0, OUT_BUILDING))), computed, given))
    state['asks'] = asks
    raw += [(0x60764a, 'h', world['turn'])]
    # a few strange units stand beside cities, and bombers within reach, for the airlift and the ring
    for unit in state['units']:
        if some(0.25):
            unit['unit_flags'] = pick((2, 0x2000, 0x2002))
        if some(0.2):
            unit['unit_type'] = pick((0, 1, 27, 28, 29, 46, 48)) if state['tiles'][
                worlds.tile_index(unit['unit_x'], unit['unit_y'])] & 15 != 10 else unit['unit_type']
        if some(0.2):
            unit['unit_home'] = 0xff
    raw += [(0x5d11f6 + 24 * g, 'b', pick((-2, -2, -1, 3))) for g in range(33)]
    raw += [(0x5d11fc + 24 * g, 'B', pick((0, 1, 3))) for g in range(33)]
    sea, other = pick((1, 1, 2, 5, 63)), pick((1, 2, 6))
    raw += [(0x61bcaf + 40 * m + k, 'B', pick((0, 0xff))) for m in range(1, 5) for k in range(8)]
    for at in range(0, len(state['tiles']), 6):   # a second landmass in the east, and tiles no person has seen
        state['tiles'][at] = state['tiles'][at] & 0xf0 | 1 if some(0.1) and state['tiles'][at + 3] == 1 else state['tiles'][at]
        if at // 6 % (worlds.WIDTH // 2) >= 13 and state['tiles'][at + 3] == 1:
            state['tiles'][at + 3] = 3
        elif state['tiles'][at + 3] == 2:
            state['tiles'][at + 3] = sea if at // 6 % (worlds.WIDTH // 2) < 10 else other
        if some(0.3):
            state['tiles'][at + 4] = 0x08
    for city in state['cities']:
        if some(0.35):
            city['founder'] = pick((1, 2, 3))
        if city['owner'] == 0 and some(0.8):      # barbarians: a unit whose successor others know
            kind = rng.randrange(1, 46)
            city['production'], state['types'][kind]['type_obsolete'] = kind, pick((-1, *[rng.randrange(90)] * 5))
            follow = rng.randrange(46)
            state['types'][follow].update(type_advance=state['types'][kind]['type_obsolete'],
                                          type_role=state['types'][kind if some(0.7) else follow]['type_role'])
    if some(0.35):
        airlift(rng, state)
    if some(0.3):                                 # nobody else has a city on the landmasses
        for civ in worlds.CIVS:
            if civ != world['current_civ']:
                state['civs'][civ]['region_cities'] = {i: 0 for i in range(4)}
                if some(0.6):
                    state['civs'][civ]['gold'] = rng.randrange(400)
    if race and some(0.6):                        # a people's civ knows the parts of a ship that the computers do not
        civs = state['civs']
        for item in (35, 36, 37):
            need = state['improvements'][item]['improvement_advance'] = pick((80, 81, 82, 83))
            for civ in worlds.CIVS:
                keep = humans >> civ & 1
                byte = civs[civ]['advances'][need // 8]
                civs[civ]['advances'][need // 8] = byte | 1 << need % 8 if keep else byte & ~(1 << need % 8)
            masks[need] = humans
        world.update(difficulty=pick((2, 3, 4, 5)), options=0, game_flags=0)
        world['wonder_city'][25] = 0
        for civ in worlds.CIVS:
            civs[civ]['region_cities'] = {i: pick((1, 2, 6)) for i in range(4)}
            civs[civ]['types_active'].update({k: 0 for k in ENVOYS})
            if not humans >> civ & 1:
                civs[civ]['treaty'] = {o: pick((4, 6, 8, 0x2001)) for o in worlds.CIVS}
    if some(0.08):                                # hardly a candidate that is worth anything
        for item, row in enumerate(state['improvements']):
            row['improvement_advance'] = -1 if item in (1, 9, 13, 23, 38) and some(0.5) else -2
        for record in state['types']:
            record['type_advance'] = -1 if some(0.02) else -2
        raw = [r for r in raw if not (0x5f4700 <= r[0] < 0x5f5380 or 0x5f6680 <= r[0] < 0x5f68a0)]
        raw += [(0x5f4713 + 40 * t, 'b', -2) for t in range(62, 80)]
        for city in state['cities']:
            if humans >> city['owner'] & 1:
                city['city_flags'] = 0x10 | pick((0, 1 << 24, 1 << 25))
    if state['units'] and some(0.3):
        state['units'][rng.randrange(len(state['units']))]['unit_id'] = 0
        restack(state)
    if some(0.25) and len(state['cities']) > 3:   # an empty city slot, never the asked one
        gone = rng.randrange(len(state['cities']))
        state['cities'][gone]['city_id'] = 0
        state['asks'] = [a for a in state['asks'] if gone not in (a[0], a[2])]
        world['wonder_city'] = [-2 if c == gone else c for c in world['wonder_city']]
    return state, raw


def restack(state):
    """Link the units of every tile again, and mark the tiles that hold some."""
    tiles, last = state['tiles'], {}
    for at in range(0, len(tiles), 6):
        tiles[at + 1] &= 0xfe
    for i, unit in enumerate(state['units']):
        place = unit['unit_x'], unit['unit_y']
        if not unit['unit_id']:
            continue                              # a dead slot is on no tile
        unit['unit_previous'], unit['unit_next'] = last.get(place, -1), -1
        if place in last:
            state['units'][last[place]]['unit_next'] = i
        last[place] = i
        at = worlds.tile_index(*place)
        tiles[at + 1] |= 1
        tiles[at + 5] = unit['unit_owner'] << 4 | tiles[at + 5] & 15


def airlift(rng, state):
    """Two cities of the civ in turn with airports, one landmass that asks for units, and people's fighters about."""
    pick = rng.choice
    owner = pick([c['owner'] for c in state['cities']])
    if not owner:
        return
    state['world']['current_civ'] = owner
    for c in state['cities'][:3]:
        c['owner'] = owner
        state['tiles'][worlds.tile_index(c['city_x'], c['city_y']) + 5] = owner << 4 | 8
    mine = [c for c in state['cities'] if c['owner'] == owner]
    policy = {i: pick((0, 1, 1, 2)) for i in range(4)}
    state['civs'][owner]['region_flags'] = policy
    for c in mine:
        c['buildings'][4] = c['buildings'][4] | 1
        c['city_flags'] &= ~0x10000
    spots = {(c['city_x'], c['city_y']) for c in mine[:rng.randrange(1, 3)]}
    homes = {(c['city_x'], c['city_y']) for c in state['cities']}
    for unit in state['units']:
        if unit['unit_owner'] == owner:
            unit['unit_x'], unit['unit_y'] = pick(sorted(spots))
        elif (unit['unit_x'], unit['unit_y']) in homes:      # the cities that changed hands are empty now
            unit['unit_id'] = 0
    kinds = [[k for k, t in enumerate(state['types']) if t['type_role'] == r and not t['type_domain'] and
              t['type_defense']] for r in (0, 1)]
    fighters = [k for k, t in enumerate(state['types']) if t['type_role'] == 3] or [28]
    for unit in state['units']:
        if (unit['unit_x'], unit['unit_y']) in spots and all(kinds):
            unit['unit_type'] = pick(kinds[pick((0, 1))])
        elif state['world']['humans'] >> unit['unit_owner'] & 1 and rng.random() < 0.4:
            unit['unit_type'] = pick(fighters)
            unit['unit_flags'] = pick((0, 0x2000))
    for civ in worlds.CIVS:
        if rng.random() < 0.7:
            state['civs'][civ]['treaty'][owner] = 0x2001
    restack(state)


# --- the wrapper, as read ------------------------------------------------------------------------------------------
class Memory:
    """Named access to a copy of the data section."""

    def __init__(self, data):
        self.data = bytearray(data)

    def get(self, address, fmt):
        return struct.unpack_from('<' + fmt, self.data, address - DATA)[0]

    def put(self, address, fmt, value):
        size = struct.calcsize(fmt)
        self.data[address - DATA:address - DATA + size] = (value & (1 << 8 * size) - 1).to_bytes(size, 'little')


def wrapper_model(m, city, item, before, has_wonder):
    """What 0x434d81 does around the chooser when no notice is shown (0x6031b8 is 1).

    `m` is the memory the chooser left, `item` its answer (or the caller's), `before` the production at entry. The
    count of the unit type built before went down by one before the chooser was asked.
    """
    rec = lambda c: 0x5fd150 + 92 * c
    owner = m.get(rec(city) + 10, 'b')
    civ = 0x5f68a0 + 3348 * owner
    humans = m.get(0x60765b, 'B')
    human = humans >> (owner & 31) & 1
    if item < 99:
        if human and not m.get(0x5d50d0, 'I'):
            stock = m.get(0x6537a8, 'i')                       # the switch penalty of a person's city, 0x4c0f37
            if m.get(0x607658, 'B') and category(item) != m.get(0x653824, 'i'):
                stock -= (stock & 0xffff) * m.get(0x5f5eca, 'B') // 100
            m.put(rec(city) + 0x1e, 'H', stock)
        m.put(rec(city) + 0x3b, 'B', item)
    now = m.get(rec(city) + 0x3b, 'b')
    if now != before and not human:
        same_old = same_new = 0
        cities = [c for c in range(m.get(0x607668, 'h')) if m.get(rec(c) + 0x56, 'I') and m.get(rec(c) + 10, 'b') == owner]
        if now <= -40 or before <= -40:
            others = [m.get(rec(c) + 0x3b, 'b') for c in cities if c != city]
            same_old, same_new = others.count(before), others.count(now)
        if now <= -40:
            wonder = -now - 40
            if before > -40:                                   # half the shields go
                stock = m.get(rec(city) + 0x1e, 'h')
                m.put(rec(city) + 0x1e, 'H', int(stock / 2))
            told = 0x5e6e90 + 28 * owner + wonder
            if not same_new:
                if before > -40 or same_old and m.get(0x607736 + 2 * (-before - 40), 'h') == -1:
                    m.put(told, 'B', m.get(told, 'B') | 1)
                elif same_old:                                 # the others building the old wonder follow
                    for c in cities:
                        if m.get(rec(c) + 0x3b, 'b') == before:
                            m.put(rec(c) + 0x3b, 'B', now)
            group = wonder // 7
            if m.get(rec(city) + 0x1e, 'h') == 0 and not m.get(civ + 0x1f + group, 'B'):
                all_have = 1
                for c in range(1, 8):
                    if humans >> c & 1:
                        all_have = int(bool(all_have and m.get(0x5f68bf + 3348 * c + group, 'B')))
                if all_have:                                   # a start for the first wonder of a group
                    points = max(0, m.get(0x607658, 'B') - 2 * m.get(civ + 0x1f + group, 'B'))
                    m.put(rec(city) + 0x1e, 'H', m.get(rec(city) + 0x1e, 'h') + points * m.get(0x5f6684 + 8 * -now, 'B'))
        elif before <= -40 and not same_old:
            wonder = -before - 40
            place = m.get(0x607736 + 2 * wonder, 'h')
            told = 0x5e6e90 + 28 * owner + wonder
            if place != city and not has_wonder(owner, wonder):
                m.put(told, 'B', m.get(told, 'B') | 2)
    if 0 <= now < 80:
        at = civ + 0x180 + now
        m.put(at, 'B', m.get(at, 'B') + 1)


def category(item):
    """0x4c0eac: a unit, an improvement, or a part of a ship, Capitalization or a wonder."""
    return 0 if item >= 0 else 1 if item > -36 else 2


# --- jobs ----------------------------------------------------------------------------------------------------------
MACHINE = None


def _cover(job):
    rows = []
    for name, memory, args, how in contexts_of(MACHINE, job):
        rows.append((name, MACHINE.whole(memory, args)['edges']))
    return job, rows


def _start():
    global MACHINE
    MACHINE = Machine()
    MACHINE.worlds, MACHINE.world = {}, World(MACHINE.native)


def changes(before, after):
    """The addresses of the data section and of the map whose bytes differ, as (first, last) runs."""
    out = []
    for base, a, b in ((DATA, before[0], after[0]), (SCRATCH, before[1], after[1])):
        if a == b:
            continue
        for at in range(0, len(a), 4096):
            if a[at:at + 4096] != b[at:at + 4096]:
                out += [base + at + k for k in range(4096) if at + k < len(a) and a[at + k] != b[at + k]]
    return out


def contexts_of(machine, job):
    suite, *rest = job
    return {'saved': saved_contexts, 'authored': authored_contexts, 'fresh': fresh_contexts}[suite](machine, *rest)


def line_of(name, out):
    """One stored row: the answer, the bests, and every candidate as kind, item, own points, weighed score."""
    b = out['best'] or dict.fromkeys(BEST, '-')
    groups = collections.OrderedDict()
    for kind, item, points, score in out['scores']:
        groups.setdefault(kind, []).append('%d' % item if score is None and points is None else
                                           '%d:%s:%s' % (item, '-' if points is None else points, '-' if score is None else score))
    return ' | '.join([name, '%d %s' % (out['answer'], ' '.join(str(b[k]) for k in BEST)),
                       *('%s %s' % (k, ' '.join(v)) for k, v in groups.items())])


def work(job):
    machine, rows = MACHINE, []
    for index, (name, memory, args, how) in enumerate(contexts_of(machine, job)):
        supply = how.get('supply', lambda: None)
        supplied = how.get('supplied')
        out = machine.whole(memory, args, supply=supply(), supplied=supplied)
        faults = []
        if 'answer' in how:
            state = Memory(out['after'][0])
            got = {'answer': out['answer'], 'own': state.get(OWN_STATE, 'I'), 'rand': state.get(RAND_STATE, 'I')}
            faults += ['%s is %d, recorded %d' % (k, got[k], how[k]) for k in got if got[k] != how[k]]
        noise = random.Random('stack %s' % name).randbytes(0x20000)
        # Only a local read before it is written could tell one filling from another: statically the stray byte alone.
        again = machine.whole(memory, args, fill=noise, supply=supply(), supplied=supplied) \
            if out['stray'] or index % 5 == 0 else out
        same = all(out[k] == again[k] for k in ('answer', 'scores', 'best'))
        bits = [(i, a >> 0 & 255, b) for (i, a), (_i, b) in zip(out['stray'], again['stray'])]
        parts = machine.parts(memory, args, out['stray'], name, supply(), supplied)
        for k in ('answer', 'scores', 'best', 'draws', 'visited'):
            if parts[k] != out[k]:
                faults.append('part by part: %s: %s, whole %s' % (k, str(parts[k])[:300], str(out[k])[:300]))
        if parts['after'] != out['after']:
            faults.append('part by part: memory at %s' % ' '.join('%x' % a for a in changes(out['after'], parts['after'])[:8]))
        rows.append({'name': name, 'line': line_of(name, out), 'edges': sorted(out['edges']), 'visited': out['visited'],
                     'draws': out['draws'], 'faults': faults, 'runs': parts['runs'], 'stack_matters': not same,
                     'stray': out['stray'], 'stray_differs': any(a != b for _i, a, b in bits),
                     'human': args[1] != 0, 'answer': out['answer'], 'best': out['best'],
                     'changed': changes(memory, out['after']) if job[0] != 'saved' else []})
    return job, rows


def jobs_of(suites, fresh=None):
    out = []
    if 'saved' in suites:
        out += [('saved', label, difficulty) for label, difficulty in saved_jobs() if label in SAVES]
    if 'authored' in suites:
        out += [('authored', n) for n in range(AUTHORED)]
    if 'fresh' in suites:
        out += [('fresh', n) for n in fresh or [*range(FRESH), *SOUGHT]]
    return out


def everything(jobs, function=None):
    """The rows of `jobs` in their order, over the machine's processors; every context starts from its own memory."""
    heavy = sorted(jobs, key=lambda j: j[0] != 'saved')          # the long ones first
    with multiprocessing.get_context('spawn').Pool(min(4, os.cpu_count() or 1), _start) as pool:
        done = dict(pool.imap_unordered(function or work, heavy))
    return [(job, row) for job in jobs for row in done[job]]


# --- what a part changes and reads, the wrapper, and the report ----------------------------------------------------
RECORDS = [('civ', 0x5f68a0, 3348, 8), ('city', 0x5fd150, 92, 256), ('unit', 0x607c58, 40, 2048), ('type', 0x5f4700, 40, 80),
           ('improvement', 0x5f6680, 8, 68), ('leader', 0x606f48, 60, 21), ('terrain', 0x5d11ec, 24, 33),
           ('landmass', 0x61bca8, 40, 256), ('wonder place', 0x607736, 2, 28), ('advance known to', 0x6076d2, 1, 100),
           ('wonder expires', 0x5f5c18, 1, 28), ('cosmic', 0x5f5eb8, 1, 22), ('rank of civ', 0x607772, 1, 8),
           ('ring', 0x5d1600, 1, 0x80)]
# Parts of the civ record that are tables by landmass, type or civ: (offset, size, element, what)
TABLES = [(0x28, 0x20, 4, 'treaties'), (0x48, 8, 1, 'attitudes'), (0x60, 13, 1, 'advances'), (0xe0, 80, 1, 'units by type'),
          (0x180, 80, 1, 'built types'), (0x1d0, 512, 2, 'military by landmass'), (0x3d0, 512, 2, 'strength by landmass'),
          (0x5d0, 256, 1, 'cities by landmass'), (0x6d0, 256, 1, 'sizes by landmass'), (0x7d0, 256, 1, 'caravans by landmass'),
          (0x8d0, 256, 1, 'marks by landmass'), (0x9d0, 256, 1, 'policy by landmass'), (0xc92, 128, 8, 'plan notes'),
          (0xb06, 12, 2, 'ship parts')]


def field(address):
    """An address in the terms of the records it lies in."""
    if address >= SCRATCH + 0x10000:
        return 'tile+%d' % ((address - SCRATCH - 0x10000) % 6) if address < SCRATCH + 0x14000 else 'a civ\'s map'
    if address >= SCRATCH:
        return 'the caller\'s two answers'
    if address >= 0x700000:
        return 'tile+%d' % ((address - 0x700000) % 6)
    for name, base, stride, count in RECORDS:
        if base <= address < base + stride * count:
            at = (address - base) % stride
            if name == 'civ':
                for start, size, element, what in TABLES:
                    if start <= at < start + size:
                        return 'civ+0x%x %s' % (start + (at - start) % element, what)
            return '%s+0x%x' % (name, at) if stride > 2 else name
    return '0x%x' % address


def survey(job):
    """What each part, with its callees, reads and changes; and the wrapper against its model."""
    machine, reads, changed, faults, wraps = MACHINE, set(), collections.Counter(), [], 0

    def on_read(_uc, _access, address, _size, _value, _data):
        if machine.mode == 'whole':
            seen.add((machine.part, address))

    def ui(purge):
        def leave(uc, _address, _size, _data):
            sp = uc.reg_read(ux.UC_X86_REG_ESP)
            uc.reg_write(ux.UC_X86_REG_EAX, 0)
            uc.reg_write(ux.UC_X86_REG_EIP, struct.unpack('<I', uc.mem_read(sp, 4))[0])
            uc.reg_write(ux.UC_X86_REG_ESP, sp + 4 + purge)
        return leave
    for name, memory, args, _how in contexts_of(machine, job):
        seen, machine.spy = set(), set()
        hooks = [machine.uc.hook_add(unicorn.UC_HOOK_MEM_READ, on_read, None, DATA, LIMIT - 1),
                 machine.uc.hook_add(unicorn.UC_HOOK_MEM_READ, on_read, None, SCRATCH, SCRATCH + pairing.SCRATCH_SIZE - 1)]
        machine.uc.ctl_flush_tb()
        out = machine.whole(memory, args)
        for hook in hooks:
            machine.uc.hook_del(hook)
        byte = lambda m, a: m[1][a - SCRATCH] if a >= SCRATCH else m[0][a - DATA]
        for part, what in {(part, field(a + k)) for part, a, size in machine.spy for k in range(size)
                           if byte(memory, a + k) != byte(out['after'], a + k)}:
            changed[part, what] += 1
        reads |= {(part, field(a)) for part, a in seen}
        machine.spy = None
        city, bare = args[0], (args[0], 0, 0)
        before = Memory(memory[0]).get(0x5fd150 + 92 * city + 0x3b, 'b')
        hooks = [machine.uc.hook_add(unicorn.UC_HOOK_CODE, ui(purge), None, a, a) for a, purge in WINDOW.items()]
        machine.uc.ctl_flush_tb()
        for item in (99, before - 1 if before > -67 else 3, -41):
            start = Memory(memory[0])
            owner = start.get(0x5fd150 + 92 * city + 10, 'b')
            at = 0x5f6a20 + 3348 * owner + before
            if 0 <= before < 80:
                start.put(at, 'B', start.get(at, 'B') - 1)
            left, answer = (bytes(start.data), memory[1]), item
            if item == 99:
                alone = machine.whole(left, bare)
                left, answer = alone['after'], alone['answer']
            model = Memory(left[0])
            wrapper_model(model, city, answer, before,
                          lambda civ, wonder, model=model: machine.whole((bytes(model.data), left[1]), (civ, wonder), routine=0x444a61)['answer'])
            got = machine.whole(memory, (city, item), routine=WRAPPER)
            wraps += 1
            if got['after'] != (bytes(model.data), left[1]):
                faults.append('%s, wrapper asked with %d: %s' % (name, item, ' '.join(
                    '%x' % a for a in changes((bytes(model.data), left[1]), got['after'])[:8])))
        for hook in hooks:
            machine.uc.hook_del(hook)
        machine.uc.ctl_flush_tb()
    return job, [(sorted(reads), sorted(changed.items()), wraps, faults)]


# The wrapper's message window and the names in it: constructor (pops its argument), destructor, copies of names.
WINDOW = {0x557b4b: 4, 0x4357c8: 0, 0x40cef0: 0, 0x47a074: 0}

DEAD = 'an earlier test in the routine or in the eligibility it asked has already decided it'
MAPS = 'needs a city or a unit on a second map'
DATA_ONLY = 'needs a state no game has'
UNREACHED = {
    **dict.fromkeys(('47fa47 jump', '47faeb jump', '480ef9 jump', '4810db jump', '4813fb jump', '481a17 jump', '481d22 jump',
                     '481dcf jump', '481ff7 jump', '48215d jump', '482349 jump', '48248c jump', '482518 jump', '48392b jump',
                     '484331 jump', '48556b fall', '4857fc fall', '485d14 jump', '4861bf fall'), DEAD),
    **dict.fromkeys(('47e430 fall', '47f424 fall', '47fee0 fall', '4802d6 fall'), MAPS),
    '47e93f jump': DATA_ONLY + ': a tile that names a unit\'s owner without a unit',
    '47e95c jump': DATA_ONLY + ': a tile that names another owner than its units have',
    '4843ec jump': DATA_ONLY + ': the byte 0x5f68e8 is 100 from a civ\'s creation, 0x48888e',
    '484287 jump': DATA_ONLY + ': an alliance beside a cease-fire or a peace',
    '484924 fall': DATA_ONLY + ': a unit role above 7'}


def why(way, address):
    return UNREACHED.get(way) or (MAPS if 0x480628 <= address < 0x480c63 else 'not produced')


def pinned(row):
    """The fields of a row that the stored digest covers."""
    return [row['line'], row['draws'], row['visited'], row['stack_matters'], row['stray']]


def report(listing, results, surveys):
    suites = collections.OrderedDict()
    taken, ways = collections.Counter(), {}
    for job, row in results:
        suites.setdefault(job[0], []).append(row)
        taken.update(tuple(e) for e in row['edges'])
    bounds = [a for _n, a in PARTS[1:]] + [END]
    for a, (fall, jump) in sorted(listing.branches.items()):
        for name, to in (('fall', fall), ('jump', jump)):
            ways['%x %s' % (a, name)] = (a, taken[a, to])
    cases = {'%x to %x' % (a, t): taken[a, t] for a, to in listing.switches.items() for t in to}
    parts = listing.describe()
    for row, (_name, start), stop in zip(parts, PARTS, bounds):
        inside = [n for a, n in ways.values() if start <= a < stop]
        row['branch_ways'], row['branch_ways_taken'] = len(inside), sum(n > 0 for n in inside)
        row['contexts'] = sum(row['part'] in r['visited'] for _j, r in results)
    missing = collections.OrderedDict()
    for way, (a, n) in ways.items():
        if not n:
            missing.setdefault(why(way, a), []).append(way)
    kinds = lambda rows: dict(sorted(collections.Counter(
        'unit' if 0 <= r['answer'] < 80 else 'none (99)' if r['answer'] >= 80 else 'improvement' if r['answer'] > -36 else
        'part of a ship' if r['answer'] > -39 else 'Capitalization' if r['answer'] == -39 else 'wonder' for r in rows).items()))
    reads, changed = collections.defaultdict(set), collections.defaultdict(collections.Counter)
    for _job, (seen, wrote, _n, _f) in surveys:
        for part, what in seen:
            reads[part].add(what)
        for (part, what), n in wrote:
            changed[part][what] += n
    everyone = [r for _j, r in results]
    faults = [r['name'] + ': ' + f for r in everyone for f in r['faults']]
    stray = [(r, item) for r in everyone for item, _b in r['stray'][:1]]
    return {
        'schema': 'totengine-original-production/1', 'issue': 119,
        'source_sha256': hashlib.sha256(MACHINE.native.data).hexdigest(),
        'edition': 'Test of Time 1.1, civ2.bak, unpatched', 'routine': '0x%x' % CHOOSER, 'wrapper': '0x%x' % WRAPPER,
        'command': 'python3 tools/original_production_check.py --out docs/evidence',
        'replaced': {'0x41b190': 'the airlift\'s message window: recorded, answers 0',
                     '0x5b11d0': 'rand(), in track P\'s contexts only: that probe\'s sequence (it was never drawn)',
                     **{'0x%x' % a: 'in the runs of the wrapper only: its message window and names' for a in WINDOW}},
        'instructions': len(listing.code), 'conditional_branches': len(listing.branches), 'parts': parts, 'seams': listing.seams(),
        'reads_with_callees': {name: sorted(reads[name]) for name, _a in PARTS},
        'changes_with_callees': {name: dict(sorted(changed[name].items())) for name, _a in PARTS if changed[name]},
        'contexts': {name: {'contexts': len(rows), 'answers': kinds(rows), 'asked_for_both_recommendations': sum(r['human'] for r in rows),
                            'scored_candidates': sum(r['line'].count(':') // 2 for r in rows),
                            'sha256': hashlib.sha256(json.dumps([pinned(r) for r in rows]).encode()).hexdigest()}
                     for name, rows in suites.items()},
        'not_run': {name: 'the save (SHA-256 %s) is not among the fixtures; %d choices' % (digest, sum(
            len(v) for (label, _d), v in saved_jobs().items() if label == name)) for name, digest in ABSENT.items()},
        'part_by_part': {'contexts': len(everyone), 'emulations': sum(r['runs'] for r in everyone), 'differing': len(faults),
                         'first': faults[:5]},
        'another_stack': {'contexts_reading_the_stray_byte': len(stray),
                          'byte_differs': sum(r['stray_differs'] for r in everyone),
                          'scores_or_answer_differ': sum(r['stack_matters'] for r in everyone),
                          'answer_differs_for_production': sorted({i for r, i in stray if r['stack_matters']})},
        'stray_byte': {'address': '0x%x' % STRAY, 'by_production': [
            {'production': i, 'local': '-0x%x' % k, 'written_before': w} for i, k, w in listing.stray()]},
        'draws': {'%s, %s' % k: n for k, n in sorted(collections.Counter(tuple(d) for r in everyone for d in r['draws']).items())},
        'branches': {'ways': len(ways), 'taken': sum(n > 0 for _a, n in ways.values()),
                     'both_ways': sum(taken[a, f] > 0 and taken[a, j] > 0 for a, (f, j) in listing.branches.items()),
                     'switch_cases': len(cases), 'switch_cases_taken': sum(n > 0 for n in cases.values()),
                     'not_taken': missing},
        'wrapper_model': {'runs': sum(n for _j, (_s, _w, n, _f) in surveys),
                          'differing': sum(len(f) for _j, (_s, _w, _n, f) in surveys),
                          'first': [x for _j, (_s, _w, _n, f) in surveys for x in f][:5]}}


HEAD = """# Every candidate's score in the original production chooser 0x47e26b (tools/original_production_check.py; #119).
# context | answer, choice, score, best improvement, its score, best unit, its score | candidates by loop:
# I improvement, W wonder (40 = the first), E envoy or caravan, U other unit; item:own points:weighed score.
# An item alone was asked and dropped before it had points; '-' is a value it was dropped before. The lowest score wins.
# saved: save difficulty city; world: track P's worlds; fresh: this probe's. '-' in the bests: the routine left early.
"""


# --- slice 2: read-only situation seams ----------------------------------------------------------------------------
SITUATION_STOPS = (0x47e704, 0x47eb86, 0x47f34b, 0x47f64f, 0x47f8d7, 0x47fc61)
SITUATION_FIELDS = (0x3fc, 0x100, 0xb0, 0x118, 0x26c, 0x48, 0x98, 0x78, 0x8c, 0x14, 0xd8)
CENSUS_FIELDS = (0x2b4, 0x6c, 0x40, 0xe0, 0x280, 0x108, 0x3c, 0x64, 0xf0, 0x2ac, 0xa4, 0x284, 0x128, 0x124, 0x4c, 0x270)
SITUATION_VECTORS = 'original-production-situation-vectors.txt'
SITUATION_REPORT = 'original-production-situation.json'
SITUATION_CASES = 1536


class SituationProbe(Machine):
    """Run the original prefix, retaining numeric inputs, callee answers and seam outputs."""

    def __init__(self):
        super().__init__()
        self.capture = None
        for address in (0x47e65b, 0x47e67d, 0x47f3b4, 0x47f725, 0x47f9e3, 0x47f9fa, 0x47fa10,
                        0x47fa9b, 0x4862f8):
            self.uc.hook_add(unicorn.UC_HOOK_CODE, self._code, None, address, address)
        self.uc.ctl_flush_tb()

    def _at(self, uc, address):
        super()._at(uc, address)
        data = self.capture
        if data is None:
            return

        def eax():
            return s32(uc.reg_read(ux.UC_X86_REG_EAX))

        if address == 0x47e65b:
            data['wonder_places'].append(eax())
        elif address == 0x47e67d:
            data['wonder_owners'].append(eax())
        elif address == SITUATION_STOPS[0]:
            data['space_race'] = self.local(0x54)
            data['inputs'] = self.read_situation_inputs()
            data['initial'] = [self.local(f) for f in SITUATION_FIELDS]
            data['initial'] += [self.native.get(p) if p else -1 for p in self.args[1:]]
        elif address == SITUATION_STOPS[1]:
            data['ring'] = [self.local(0x26c), self.local(0xd4)]
        elif address == SITUATION_STOPS[2]:
            data['census'] = [self.local(f) for f in CENSUS_FIELDS]
            data['census'] += [self.local(0x268 - 4 * t) for t in range(80)]
            data['census'] += [self.local(0x3f8 - 4 * t) for t in range(80)]
            data['census'] += list(uc.mem_read(self.ebp - 0xcc, 28))
        elif address == 0x47f3b4:
            data['looked_for_city'] = True
        elif address == SITUATION_STOPS[3]:
            data['room'] = [self.local(0x104), self.local(0x2c) if data['looked_for_city'] else -1, self.local(0x38)]
        elif address == 0x47f725:
            data['eligibility'].append([self.local(0xf8), int(eax() != 0)])
        elif address in (0x47f9e3, 0x47f9fa, 0x47fa10):
            data['stack'][(0x47f9e3, 0x47fa10, 0x47f9fa).index(address)] = eax()
        elif address == 0x47fa9b:
            data['stack'][3] = int(eax() != 0)
        elif address == SITUATION_STOPS[-1]:
            wanted = self.local(0x10c) if data['stack'][0] else -1
            data['defence'] = [self.local(f) for f in (0x30, 0x278)] + [wanted, self.local(0x80), self.local(0x2b0)]
            self.stopped = address
            uc.emu_stop()
        elif address == 0x4862f8:
            data['early'] = eax()

    def read_situation_inputs(self):
        """Decode fields read by the slice from an authored map, before the ring runs."""
        get = self.native.get
        def byte(a):
            return get(a, '<B')
        def signed(a):
            return get(a, '<b')
        def word(a):
            return get(a, '<h')
        def dword(a):
            return get(a, '<I')

        width, height, tiles = word(0x6705a0), word(0x6705a2), dword(0x5deaa8)
        assert not dword(0x6762f8)
        def landmass(x, y):
            if 0 <= x < width and 0 <= y < height:
                return byte(tiles + (y * (width // 2) + x // 2) * 6 + 3)
            return byte(0x672863)

        city_index = self.args[0]
        city = 0x5fd150 + 92 * city_index
        owner = byte(city + 10)
        region = landmass(word(city), word(city + 2))
        civ = 3348 * owner
        totals = [get(TOTALS[k]) for k in ('food', 'settler_food', 'settlers', 'shields', 'support',
                                         'trade', 'trade_lost', 'happy', 'unhappy', 'row')]
        common = [city_index, width, int(bool(word(0x607638) & 0x8000)), byte(0x60765b), word(0x607640) & 0xffff,
                  byte(0x5f5eba), byte(0x607658), byte(0x5f7270 + civ + region),
                  int(byte(0x5f7170 + civ + region) != 0), signed(0x606f48 + 60 * word(0x5f68ae + civ)),
                  byte(0x5f68bd + civ), word(0x5f6910 + civ), int(bool(self.args[1])), int(bool(self.args[2]))]
        cities = []
        for i in range(word(0x607668)):
            c = 0x5fd150 + 92 * i
            assert word(c + 4) == 0
            x, y = word(c), word(c + 2)
            cities.append([int(dword(c + 86) != 0), x, y, landmass(x, y), byte(c + 10), byte(c + 12), signed(c + 11),
                           dword(c + 6), signed(c + 59), word(c + 30), byte(c + 83),
                           int.from_bytes(self.uc.mem_read(c + 54, 5), 'little')])
        units = []
        for i in range(word(0x607666)):
            u = 0x607c58 + 40 * i
            assert word(u + 4) == 0
            units.append([int(dword(u + 30) != 0), byte(u + 9), byte(u + 8),
                          landmass(word(u), word(u + 2)), word(u + 6) & 0xffff, byte(u + 18)])
        types = [[signed(t + 18), word(t + 4) & 0xffff, signed(t + 19), signed(t + 8), byte(t + 20)]
                 for t in range(0x5f4700, 0x5f4700 + 80 * 40, 40)]
        wonders = [[place, works, byte(0x5f6684 + (40 + i) * 8)]
                   for i, (place, works) in enumerate(zip(self.capture['wonder_places'], self.capture['wonder_owners'], strict=True))]
        notes = [[signed(n + 6), landmass(word(n), word(n + 2))]
                 for n in range(0x5f7532 + civ, 0x5f7532 + civ + 16 * 8, 8)]
        treaties = [dword(0x5f68c8 + civ + 4 * i) for i in range(8)]
        local_cities = [byte(0x5f6e70 + 3348 * i + region) for i in range(8)]
        knowers = list(self.uc.mem_read(0x6076d2, 100))

        def rows(table):
            return [x for row in table for x in row]

        return [common + totals, treaties + local_cities, [len(cities)] + rows(cities),
                [len(units)] + rows(units), rows(types), rows(wonders), rows(notes), knowers]

    def situation(self, memory, args):
        data = {'looked_for_city': False, 'early': -1, 'defence': [], 'eligibility': [],
                'wonder_places': [], 'wonder_owners': [], 'stack': [0, 0, 0, 0]}
        self.capture = data
        self.spy = set()
        try:
            result = self.whole(memory, args)
            assert not result['draws'], result['draws']
            assert bool(data['defence']) != (data['early'] >= 0)
            for address in (RAND_STATE, OWN_STATE):
                start = address - DATA
                assert memory[0][start:start + 4] == result['after'][0][start:start + 4]
            return data, result['edges'], self.spy
        finally:
            self.capture = None
            self.spy = None


def situation_worker_init():
    global MACHINE
    MACHINE = SituationProbe()
    MACHINE.world = World(MACHINE.native)


def situation_state(number):
    state, raw = fresh_state(number)
    world = state['world']
    # Settings that do not offer space victory, plus a few unscreened worlds to
    # measure how many actual space-race calls this slice refuses.
    if number % 4:
        world['options'] |= 0x80
    if number % 5 == 0:
        world['options'] |= 0x8000
    if number >= 5050:
        return state, raw

    # Authored boundary cases: keep the original's computed totals, then give
    # it known owners, city sizes, units and advance masks at the chooser.
    variation = number - 5000
    index, _, computed, given = state['asks'][0]
    city = state['cities'][index]
    owner = 0 if variation < 15 else 2
    city.update(owner=owner, founder=owner, size=(3, 4, 6, 7, 8, 12)[variation % 6],
                city_flags=0x80000, production=12)
    at = worlds.tile_index(city['city_x'], city['city_y'])
    state['tiles'][at + 5] = owner << 4 | 8
    world['options'] |= 0x80
    world['humans'] = 2 if variation % 2 else 0
    world['difficulty'] = variation % 6
    notes = variation % 8
    record = state['civs'][owner]
    region = state['tiles'][at + 3]
    record['region_flags'][region] = (0, 1, 4, 5)[variation % 4]
    record['government'] = (0, 1, 2, 4, 5, 6)[variation % 6]
    record['cities_total'] = (3, 8, 12)[variation % 3]
    for i in range(notes):
        record['goal_kind'][i] = 1
        base = 0x5f7532 + owner * 3348 + i * 8
        raw += [(base, 'h', city['city_x']), (base + 2, 'h', city['city_y']), (base + 4, 'h', 0)]
    given = {**given, 'settlers': 0}
    args = (index, OUT_UNIT, OUT_BUILDING)
    if variation < 15:
        city['production'] = (0, -1, 12, 12, 12)[variation % 5]
        state['types'][12].update(type_role=1, type_obsolete=42 if variation != 13 else -1)
        for t, kind in enumerate(state['types']):
            if kind['type_advance'] == 42 or t in (16, 19):
                kind['type_advance'] = -2
        for t in (16, 19):
            state['types'][t].update(type_role=1, type_advance=42)
            raw += [(0x5f4714 + t * 40, 'B', 0 if variation == 7 and t == 16 else 0xff)]
        world['knowledge'][28] = 2 if variation % 2 else 0
        world['knowledge'][42] = (0, 2, 6, 0x82, 0x84)[variation % 5]
        if variation == 4:
            world['knowledge'][42] = 2       # one knower, above the difficulty gate
        if variation == 12:
            world['humans'] = 2              # two knowers, one human, at difficulty zero
    elif variation < 29:
        args = (index, 0, 0) if variation % 2 else (index, 0, OUT_BUILDING)
        state['units'] = []
        record['government'] = variation % 3
        for t in (3, 6, 9):
            state['types'][t].update(type_role=1, type_domain=0, type_advance=-1, type_obsolete=-1,
                                     type_flags_high=1 if t == 9 else 0, type_defense=8)
            raw += [(0x5f4714 + t * 40, 'B', 0xff)]
        restack(state)
    else:
        city['buildings'][0] = (city['buildings'][0] & ~2) | (2 if variation % 2 else 0)
        if variation % 3 == 0:
            city.update(production=-40, shield_box=40)
        state['types'][3].update(type_role=1, type_domain=0)
        state['types'][6].update(type_role=2, type_domain=2)
        state['types'][9].update(type_role=4, type_domain=2)
        place = (city['city_x'], city['city_y'])
        for unit in state['units']:
            if (unit['unit_x'], unit['unit_y']) == place:
                unit['unit_id'] = 0
        kinds = [3] * (1 + variation % 2) + [6] * (variation % 3) + [9] * (variation % 4) + [0]
        for t in kinds:
            state['units'].append(dict(unit_x=place[0], unit_y=place[1], unit_owner=owner, unit_type=t,
                                       unit_flags=0x0200 if t == 0 else 0, unit_home=index,
                                       unit_order=0xff, unit_id=len(state['units']) + 1))
        restack(state)
    state['asks'][0] = (index, args, computed, given)
    return state, raw


def situation_job(number):
    encoded = []
    for label, memory, args, _ in prepared_contexts(MACHINE, number, *situation_state(number)):
        case, edges, writes = MACHINE.situation(memory, args)
        if case['space_race']:
            encoded.append(None)
            continue
        eligibility = [x for question in case['eligibility'] for x in question]
        fields = [*case['inputs'], case['initial'], case['ring'], case['census'], case['room'],
                  [case['early'], *eligibility], case['stack'], case['defence'] or [-1]]
        line = ' | '.join([label, *(' '.join(map(str, row)) for row in fields)])
        encoded.append((line, edges, writes))
    return encoded


def situation_evidence(out_dir, check_dir):
    lines, edges, writes = [], set(), set()
    excluded = 0
    with multiprocessing.get_context('spawn').Pool(min(4, os.cpu_count() or 1), situation_worker_init) as pool:
        for batch in pool.imap(situation_job, range(5000, 5600)):
            for row in batch:
                if row is None:
                    excluded += 1
                    continue
                line, observed, written = row
                lines.append(line)
                edges.update(observed)
                writes.update(written)
                if len(lines) == SITUATION_CASES:
                    break
            if len(lines) == SITUATION_CASES:
                break
    assert len(lines) == SITUATION_CASES, (len(lines), excluded)
    script = 'tools/original_production_check.py'
    command = f'CIVTOT_HOME=/path/to/CIVTOT python3 {script} --situation'
    vectors = '# Native Test of Time 1.1 situation inputs, callee answers and seam outputs.\n' + '\n'.join(lines) + '\n'
    ranges = [(CHOOSER, SITUATION_STOPS[0]), *zip(SITUATION_STOPS[1:-1], SITUATION_STOPS[2:])]
    listing = Machine().listing
    report = {
        'edition': 'Test of Time 1.1 (civ2.bak, unpatched)',
        'executable_sha256': hashlib.sha256((Path(os.environ['CIVTOT_HOME']) / 'civ2.bak').read_bytes()).hexdigest(),
        'command': command + ' --check docs/evidence',
        'contexts': len(lines),
        'excluded_space_race': excluded,
        'early_returns': sum(line.split(' | ')[-3].split()[0] != '-1' for line in lines),
        'branch_ways': {f'{a:x}..{b:x}': [sum(a <= x < b for x, _ in edges if x in listing.branches),
                                        2 * sum(a <= x < b for x in listing.branches)] for a, b in ranges},
        'uncovered_branch_ways': [f'{address:x}->{destination:x}'
                                  for address, ways in sorted(listing.branches.items())
                                  if any(lo <= address < hi for lo, hi in ranges)
                                  for destination in ways if (address, destination) not in edges],
        'writes_outside_stack': sorted({f'{part}:{address:x}/{size}' for part, address, size in writes
                                       if part != 'ring' and not SCRATCH <= address < SCRATCH + pairing.SCRATCH_SIZE}),
        'vectors_sha256': hashlib.sha256(vectors.encode()).hexdigest(),
        'boundary': 'Original recalculation and prefix with original callees. Captured the ring outputs for slice 4, '
                    'and active-wonder, unit eligibility, stack and neighbour answers. '
                    'Stopped before sales or at an early return. Synthetic single-map non-network contexts.',
    }
    failed = False
    for name, value in ((SITUATION_VECTORS, vectors), (SITUATION_REPORT, json.dumps(report, indent=2) + '\n')):
        if out_dir:
            (out_dir / name).write_text(value)
        if check_dir:
            same = (check_dir / name).read_text() == value
            print(f'{"ok" if same else "FAIL"} {name}')
            failed |= not same
    print(json.dumps({k: report[k] for k in ('contexts', 'early_returns', 'excluded_space_race', 'branch_ways')}, indent=2))
    return int(failed)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--map', action='store_true', help='the static part alone')
    ap.add_argument('--out', type=Path, help='write original-production.json and original-production-scores.txt here')
    ap.add_argument('--check', type=Path, help='compare with the files stored here')
    ap.add_argument('--suite', action='append', choices=('saved', 'authored', 'fresh'), help='run these alone, write nothing')
    ap.add_argument('--situation', action='store_true', help='run the slice 2 prefix and capture its seams')
    args = ap.parse_args()
    if args.situation:
        return situation_evidence(args.out, args.check)
    _start()
    listing = MACHINE.listing
    if args.map:
        print(json.dumps({'parts': listing.describe(), 'seams': listing.seams()}, indent=1))
        return 0
    results = everything(jobs_of(args.suite or ('saved', 'authored', 'fresh')))
    faults = [r['name'] + ': ' + f for _j, r in results for f in r['faults']]
    print('%d contexts, %d differ part by part or from a recorded choice' % (len(results), len(faults)))
    for fault in faults[:10]:
        print('  ' + fault)
    if args.suite:
        return bool(faults)
    surveys = everything([('fresh', n) for n in [*range(0, FRESH, 5), *SOUGHT]], survey)
    record = report(listing, results, surveys)
    files = {'original-production.json': json.dumps(record, indent=1) + '\n',
             'original-production-scores.txt': HEAD + ''.join(
                 r['line'] + '\n' for j, r in results if not r['name'].endswith('supplied') and j[1] != 'std1-final_Ph_Auto.SAV')}
    b, w = record['branches'], record['wrapper_model']
    print('branch ways %d of %d, both ways %d of %d; wrapper %d runs, %d differ' % (
        b['taken'], b['ways'], b['both_ways'], record['conditional_branches'], w['runs'], w['differing']))
    failed = bool(faults or w['differing'])
    for name, text in files.items():
        if args.out:
            (args.out / name).write_text(text)
        if args.check:
            same = (args.check / name).read_text() == text
            print('%s %s' % ('ok   ' if same else 'FAIL', name))
            failed |= not same
    return int(failed)


if __name__ == '__main__':
    sys.exit(main())
