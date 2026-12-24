#!/usr/bin/env python3
"""Pair a routine of Test of Time 1.1 with its MGE 5.4.0f counterpart, from both programs' bytes (#778, #779).

The shared part of the track's probes, and a check of its own. Given one entry
point in each executable it decodes both routines (following branches and switch
tables), hides what a different link order changes (addresses of globals, branch
and call targets) and aligns the rest instruction by instruction. The alignment
gives, for each global operand of the ToT routine, the operand the MGE routine
has in the same place: the correspondence the probes use to write one state into
both programs. No address of one build is ever used in the other, and an operand
that aligns with two different ones is an error for whoever asks for it.

`Native` runs a routine of the mapped executable under Unicorn. Nothing is
launched, no file is written, and a call is replaced only when a probe names it.

What an alignment shows is static: equal instructions are not an observation of
equal behaviour, because the data and the callees may differ.

  python3 tools/edition_pair_check.py --self-test       # synthetic bytes, no installation
  python3 tools/edition_pair_check.py TOT_ENTRY MGE_ENTRY [--diff] [--closure N]
"""
import argparse
import difflib
import os
import struct
import sys

try:
    import capstone
    import unicorn
    from unicorn import UC_HOOK_CODE, UC_HOOK_MEM_READ, UC_HOOK_MEM_UNMAPPED
    from unicorn.x86_const import (UC_X86_REG_EAX, UC_X86_REG_EBP, UC_X86_REG_ECX, UC_X86_REG_EIP, UC_X86_REG_ESP)
except ImportError:  # the same requirement as every native probe in this repository
    capstone = unicorn = None

import edition_switch_check as switch

SCRATCH, SENTINEL = 0x60000000, switch.SENTINEL   # free memory for objects the probe builds itself
SCRATCH_SIZE = 0x40000


class Unpaired(ValueError):
    """The two routines do not say what this ToT operand corresponds to."""


class Native(switch.Image):
    """An executable that can be decoded by routine and run with named substitutions."""

    def __init__(self, path, label):
        super().__init__(path, label)
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        self.md.detail = True
        self.uc.mem_map(SCRATCH, SCRATCH_SIZE)
        self.uc.mem_map(0, 0x1000)               # fs:[0], the exception chain; the rest of the page is refused
        self._functions = {}
        self.pristine = None

    # --- decoding -------------------------------------------------------
    def in_image(self, value):
        return any(self.base + va <= value < self.base + va + max(vsz, rsz)
                   for _n, va, vsz, _r, rsz in self.sections)

    def in_code(self, value):
        _n, va, _v, _r, rsz = self.sections[0]
        return self.base + va <= value < self.base + va + rsz

    def thunk(self, address):
        while self.read(address, 1) == b'\xe9':
            address = (address + 5 + self.u32(address + 1)) & 0xffffffff
        return address

    def function(self, entry):
        """Every instruction reachable from `entry` without calls, in address order."""
        if entry in self._functions:
            return self._functions[entry]
        seen, todo = {}, [entry]
        while todo:
            address = todo.pop()
            while address not in seen:
                ins = next(self.md.disasm(self.read(address, 16), address, 1), None)
                if ins is None:
                    raise ValueError('%s: undecodable byte at 0x%x' % (self.label, address))
                seen[address] = ins
                if ins.mnemonic in ('ret', 'retf', 'int3'):
                    break
                if ins.group(capstone.CS_GRP_JUMP):
                    op = ins.operands[0]
                    if op.type == capstone.x86.X86_OP_IMM:
                        todo.append(op.imm & 0xffffffff)
                    elif op.type == capstone.x86.X86_OP_MEM and op.mem.scale == 4:
                        table = op.mem.disp & 0xffffffff
                        while table not in seen and self.in_code(self.u32(table)):
                            target = self.u32(table)
                            if not entry <= target < entry + 0x20000:
                                break
                            todo.append(target)
                            table += 4
                    if ins.mnemonic == 'jmp':
                        break
                address += ins.size
        out = [seen[a] for a in sorted(seen)]
        self._functions[entry] = out
        return out

    def shape(self, ins):
        """(what the instruction says without addresses, its global operands, its call target)."""
        text, places, call = [ins.mnemonic], [], None
        branch = ins.group(capstone.CS_GRP_JUMP) or ins.group(capstone.CS_GRP_CALL)
        for op in ins.operands:
            if op.type == capstone.x86.X86_OP_REG:
                text.append(ins.reg_name(op.reg))
            elif op.type == capstone.x86.X86_OP_IMM:
                value = op.imm & 0xffffffff
                if branch:
                    text.append('->')
                    if ins.mnemonic == 'call':
                        call = self.thunk(value)
                elif self.in_image(value):
                    text.append('&global')
                    places.append(value)
                else:
                    text.append(hex(value))
            else:
                m, value = op.mem, op.mem.disp & 0xffffffff
                shown = 'global' if self.in_image(value) else hex(value)
                if shown == 'global':
                    places.append(value)
                text.append('%d[%s+%s*%d+%s]' % (op.size, ins.reg_name(m.base) if m.base else '',
                                                 ins.reg_name(m.index) if m.index else '', m.scale, shown))
        return ' '.join(text), places, call

    def places(self, entry):
        """For each instruction: its loose shape, and its global operands with their strides.

        The loose shape forgets what a record size or a frame layout changes: local
        slots, scale factors and the arithmetic that multiplies an index. A linear
        reading of that arithmetic gives, for each operand, the strides of the
        indices it adds up: `lea eax,[eax+eax*2]; shl eax,3; sub eax,ecx;
        mov al,[eax*4+G]` reads G with stride 92.
        """
        x86, fresh = capstone.x86, iter(range(1 << 30))
        regs, out = {}, []

        def whole(reg):
            name = self.md.reg_name(reg)
            return {'al': 'eax', 'ah': 'eax', 'ax': 'eax', 'bl': 'ebx', 'bh': 'ebx', 'bx': 'ebx', 'cl': 'ecx',
                    'ch': 'ecx', 'cx': 'ecx', 'dl': 'edx', 'dh': 'edx', 'dx': 'edx', 'si': 'esi',
                    'di': 'edi'}.get(name, name)

        def value(reg):
            return regs.setdefault(whole(reg), {next(fresh): 1})

        def add(a, b, k=1):
            total = dict(a)
            for sym, coefficient in b.items():
                total[sym] = total.get(sym, 0) + k * coefficient
            return {sym: c for sym, c in total.items() if c}

        for ins in self.function(entry):
            ops, name = ins.operands, ins.mnemonic
            shape, found = [name], []
            for op in ops:
                if op.type != x86.X86_OP_MEM:
                    continue
                m, disp = op.mem, op.mem.disp & 0xffffffff
                if self.in_image(disp):
                    terms = value(m.base) if m.base else {}
                    if m.index:
                        terms = add(terms, value(m.index), m.scale)
                    found.append((disp, op.size, tuple(sorted(terms.values(), reverse=True))))
            for op in ops:
                if op.type == x86.X86_OP_REG:
                    shape.append(ins.reg_name(op.reg))
                elif op.type == x86.X86_OP_IMM:
                    v = op.imm & 0xffffffff
                    if ins.group(capstone.CS_GRP_JUMP) or ins.group(capstone.CS_GRP_CALL):
                        shape.append('->')
                    elif self.in_image(v):
                        shape.append('&global')
                        found.append((v, 0, ()))
                    else:
                        shape.append(hex(v))
                elif self.in_image(op.mem.disp & 0xffffffff):
                    shape.append('global')
                elif op.mem.base and ins.reg_name(op.mem.base) == 'ebp' and op.mem.disp < 0:
                    shape.append('%d local' % op.size)
                else:
                    shape.append('%d[+%x]' % (op.size, op.mem.disp & 0xffffffff))
            index = False
            if len(ops) >= 2 and ops[0].type == x86.X86_OP_REG and ops[0].size == 4:
                a, b, dst = ops[0], ops[1], whole(ops[0].reg)
                if name == 'mov' and b.type == x86.X86_OP_REG:
                    regs[dst] = value(b.reg)
                    index = True
                elif name == 'lea':
                    m, terms = b.mem, {}
                    if m.base:
                        terms = add(terms, value(m.base))
                    if m.index:
                        terms = add(terms, value(m.index), m.scale)
                    regs[dst] = terms
                    index = not self.in_image(m.disp & 0xffffffff) and ins.reg_name(m.base) != 'ebp'
                elif name == 'shl' and b.type == x86.X86_OP_IMM:
                    regs[dst] = {s: c << b.imm for s, c in value(a.reg).items()}
                    index = True
                elif name in ('add', 'sub') and b.type == x86.X86_OP_REG:
                    regs[dst] = add(value(a.reg), value(b.reg), 1 if name == 'add' else -1)
                    index = True
                elif name in ('add', 'sub') and b.type == x86.X86_OP_IMM or name == 'cmp' or name == 'test':
                    pass
                elif name == 'xor' and b.type == x86.X86_OP_REG and a.reg == b.reg or \
                        name == 'mov' and b.type == x86.X86_OP_IMM:
                    regs[dst] = {}
                else:
                    regs[dst] = {next(fresh): 1}
            elif ops and ops[0].type == x86.X86_OP_REG and name not in ('push', 'cmp', 'test'):
                regs[whole(ops[0].reg)] = {next(fresh): 1}
            elif name in ('call', 'cdq', 'idiv', 'div', 'mul'):
                for reg in ('eax', 'ecx', 'edx'):
                    regs[reg] = {next(fresh): 1}
            call = self.thunk(ops[0].imm & 0xffffffff) if name == 'call' and ops[0].type == x86.X86_OP_IMM else None
            out.append((ins.address, 'index' if index else ' '.join(shape), found, call))
        return out

    # --- running --------------------------------------------------------
    def freeze(self):
        """Remember the mapped data, so that every context starts from the same memory.

        The code section is left out: no routine writes it, and `reset` checks that.
        """
        _n, va, vsz, _r, rsz = self.sections[0]
        self.data_start = self.base + (va + max(vsz, rsz) + 0xfff & ~0xfff)
        self.pristine = bytes(self.uc.mem_read(self.data_start, self.base + self.size - self.data_start))

        def on_code_write(_uc, _access, address, _size, _value, _data):
            raise RuntimeError('%s: the code at 0x%x is written' % (self.label, address))
        self.uc.hook_add(unicorn.UC_HOOK_MEM_WRITE, on_code_write, None, self.base, self.data_start - 1)

    def reset(self):
        if self.pristine is None:
            self.freeze()
        self.uc.mem_write(self.data_start, self.pristine)
        self.uc.mem_write(SCRATCH, bytes(SCRATCH_SIZE))
        self.uc.mem_write(switch.STACK, bytes(0x20000))

    def argument(self, index, fmt='<i'):
        """An argument of the routine whose entry stopped the last run."""
        return self.get(self.uc.reg_read(UC_X86_REG_ESP) + 4 + 4 * index, fmt)

    def callers(self, limit=8):
        """The return addresses on the frame chain where the last run stopped, for a readable error."""
        frame, out = self.uc.reg_read(UC_X86_REG_EBP), []
        while switch.STACK < frame < switch.STACK + 0x1f000 and len(out) < limit:
            out.append('%x' % self.get(frame + 4, '<I'))
            frame = self.get(frame, '<I')
        return ' < '.join(out)

    def put(self, address, value, fmt='<i'):
        self.uc.mem_write(address, struct.pack(fmt, value))

    def get(self, address, fmt='<i'):
        return struct.unpack(fmt, self.uc.mem_read(address, struct.calcsize(fmt)))[0]

    def displacement(self, address, operand=None):
        """The memory displacement (or the immediate) that the instruction at `address` carries.

        A record's field offsets differ between the builds; a probe names the
        instruction that reads the field and takes the offset from its bytes.
        """
        ins = next(self.md.disasm(self.read(address, 16), address, 1))
        kind = capstone.x86.X86_OP_IMM if operand == 'imm' else capstone.x86.X86_OP_MEM
        for op in ins.operands:
            if op.type == kind:
                return op.imm & 0xffffffff if operand == 'imm' else op.mem.disp & 0xffffffff
        raise ValueError('%s: no such operand at 0x%x: %s %s' % (self.label, address, ins.mnemonic, ins.op_str))

    def run(self, entry, args=(), this=None, replace=None, stops=(), count=2_000_000, reads=None, trail=None,
            watch=None):
        """Run `entry` to its return, or to the first address in `stops`; return signed eax.

        `replace` maps a routine address to f(native, args_reader) returning eax, or
        (eax, bytes of arguments the callee pops). Any call outside the image is an
        error, so an unnamed operating-system call cannot pass unnoticed. `watch` maps
        an address to f(native, args_reader), called on arrival; the routine still runs.
        """
        replace, stopped, failure, raised = replace or {}, [None], [], []
        esp = switch.STACK + 0x18000
        for arg in reversed(args):
            esp -= 4
            self.put(esp, arg & 0xffffffff, '<I')
        esp -= 4
        self.put(esp, SENTINEL, '<I')
        self.uc.reg_write(UC_X86_REG_ESP, esp)
        self.uc.reg_write(UC_X86_REG_EBP, switch.STACK + 0x1f000)
        if this is not None:
            self.uc.reg_write(UC_X86_REG_ECX, this)

        def on_code(uc, address, _size, _data):
            if trail is not None:
                trail.append(address)
            if address in stops:
                stopped[0] = address
                uc.emu_stop()
            elif address in replace:
                sp = uc.reg_read(UC_X86_REG_ESP)
                try:
                    result = replace[address](self, lambda i, fmt='<i', sp=sp: self.get(sp + 4 + 4 * i, fmt))
                except Exception as error:      # Unicorn would swallow it
                    raised.append(error)
                    uc.emu_stop()
                    return
                eax, purge = result if isinstance(result, tuple) else (result or 0, 0)
                uc.reg_write(UC_X86_REG_EAX, eax & 0xffffffff)
                uc.reg_write(UC_X86_REG_ESP, sp + 4 + purge)
                uc.reg_write(UC_X86_REG_EIP, self.get(sp, '<I'))

        def on_bad(_uc, _access, address, size, _value, _data):
            failure.append('unmapped access of %d at 0x%x' % (size, address))
            return False
        def on_null(uc, _access, address, size, _value, _data):
            failure.append('null page access of %d at 0x%x' % (size, address))
            uc.emu_stop()
        hooks = [self.uc.hook_add(UC_HOOK_MEM_UNMAPPED, on_bad),
                 self.uc.hook_add(unicorn.UC_HOOK_MEM_READ | unicorn.UC_HOOK_MEM_WRITE, on_null, None, 4, 0xfff)]
        for place, seen in (watch or {}).items():
            def on_watch(uc, _a, _s, _d, seen=seen):
                sp = uc.reg_read(UC_X86_REG_ESP)
                seen(self, lambda i, fmt='<i': self.get(sp + 4 + 4 * i, fmt))
            hooks.append(self.uc.hook_add(UC_HOOK_CODE, on_watch, None, place, place))
        if trail is not None:
            hooks.append(self.uc.hook_add(UC_HOOK_CODE, on_code))
        else:
            hooks += [self.uc.hook_add(UC_HOOK_CODE, on_code, None, a, a) for a in set(stops) | set(replace)]
        if reads is not None:
            hooks.append(self.uc.hook_add(UC_HOOK_MEM_READ,
                                          lambda _u, _t, a, s, _v, _d: reads.append((a, s))))
        self.uc.ctl_flush_tb()      # a block translated before a hook existed would run without it
        try:
            self.uc.emu_start(entry, SENTINEL, count=count)
        except unicorn.UcError as error:
            raise RuntimeError('%s: 0x%x stopped at 0x%x: %s %s, called from %s' % (
                self.label, entry, self.uc.reg_read(UC_X86_REG_EIP), error, failure, self.callers())) from error
        finally:
            for hook in hooks:
                self.uc.hook_del(hook)
        if raised:
            raise raised[0]
        at = self.uc.reg_read(UC_X86_REG_EIP)
        if failure or stopped[0] is None and at != SENTINEL:
            raise RuntimeError('%s: 0x%x did not return within %d instructions (at 0x%x) %s, called from %s' % (
                self.label, entry, count, at, failure, self.callers()))
        self.stopped = stopped[0]
        return switch.s32(self.uc.reg_read(UC_X86_REG_EAX))


class Pair:
    """The correspondence of operands and callees found in any number of routine pairs."""

    def __init__(self, tot, mge):
        self.tot, self.mge = tot, mge
        self.globals, self.calls, self.routines = {}, {}, {}
        self.votes, self.call_votes, self.learned = {}, {}, set()

    def align(self, tot_entry, mge_entry, name=None):
        """Align one routine pair, learn its operands, and return the static comparison."""
        key = (tot_entry, mge_entry)
        if key in self.routines:
            return self.routines[key]
        a = [(i, *self.tot.shape(i)) for i in self.tot.function(tot_entry)]
        b = [(i, *self.mge.shape(i)) for i in self.mge.function(mge_entry)]
        sa, sb = [x[1] for x in a], [x[1] for x in b]
        blocks = [('equal', 0, len(a), 0, len(b))] if sa == sb else \
            difflib.SequenceMatcher(None, sa, sb, autojunk=False).get_opcodes()
        equal, changes = 0, []
        for tag, i0, i1, j0, j1 in blocks:
            if tag == 'equal':
                equal += i1 - i0
                for x, y in zip(a[i0:i1], b[j0:j1]):
                    for p, q in zip(x[2], y[2]):
                        self.globals.setdefault(p, {}).setdefault(q, []).append((x[0].address, y[0].address))
                    if x[3] is not None:
                        self.calls.setdefault(x[3], set()).add(y[3])
            else:
                changes.append({'tot': ['%x %s %s' % (x[0].address, x[0].mnemonic, x[0].op_str) for x in a[i0:i1]],
                                'mge': ['%x %s %s' % (y[0].address, y[0].mnemonic, y[0].op_str) for y in b[j0:j1]]})
        out = {'name': name, 'tot': hex(tot_entry), 'mge': hex(mge_entry), 'tot_instructions': len(a),
               'mge_instructions': len(b), 'equal_instructions': equal, 'changes': changes,
               'callees': sorted({(x[3], y[3]) for tag, i0, i1, j0, j1 in blocks if tag == 'equal'
                                  for x, y in zip(a[i0:i1], b[j0:j1]) if x[3] is not None})}
        self.routines[key] = out
        return out

    def learn(self, tot_entry, mge_entry, depth=0):
        """Align loosely, to learn which operand and stride stand for which, `depth` calls deep."""
        if (tot_entry, mge_entry) in self.learned:
            return
        self.learned.add((tot_entry, mge_entry))

        def units(native, entry):
            rows = []
            for row in native.places(entry):
                if row[1] != 'index' or not rows or rows[-1][1] != 'index':
                    rows.append(row)
            return rows
        a, b = units(self.tot, tot_entry), units(self.mge, mge_entry)
        matcher = difflib.SequenceMatcher(None, [x[1] for x in a], [y[1] for y in b], autojunk=False)
        for tag, i0, i1, j0, _j1 in matcher.get_opcodes():
            if tag != 'equal' or i1 - i0 < 3:
                continue
            weight = 1 + (i1 - i0 >= 8)              # a long equal run says more than a short one
            for x, y in zip(a[i0:i1], b[j0:]):
                for p, q in zip(x[2], y[2]):
                    if len(p[2]) == len(q[2]):
                        votes = self.votes.setdefault(p[0], {})
                        votes[q[0], p[1:], q[1:]] = votes.get((q[0], p[1:], q[1:]), 0) + weight
                if x[3] is not None and y[3] is not None:
                    votes = self.call_votes.setdefault(x[3], {})
                    votes[y[3]] = votes.get(y[3], 0) + 1
                    if depth:
                        self.learn(x[3], y[3], depth - 1)

    def place(self, tot_address):
        """((ToT address, size, strides), (MGE address, size, strides)) of one operand, by clear majority."""
        totals = {}
        for (q, _p, _r), count in self.votes.get(tot_address, {}).items():
            totals[q] = totals.get(q, 0) + count
        ranked = sorted(totals.items(), key=lambda kv: -kv[1])
        if not ranked or len(ranked) > 1 and ranked[0][1] < 3 * ranked[1][1]:
            raise Unpaired('0x%x: %s' % (tot_address, {hex(q): c for q, c in ranked[:4]}))
        best = max(((v, c) for v, c in self.votes[tot_address].items() if v[0] == ranked[0][0]),
                   key=lambda vc: (len(vc[0][1][1]), vc[1]))[0]
        return (tot_address, *best[1]), (best[0], *best[2])

    def supported(self, tot_address, reach=0x40):
        """Whether another learned operand near this one lies at the same distance in both builds."""
        (a, _s, _t), (b, _u, _v) = self.place(tot_address)
        for other in self.votes:
            if 0 < abs(other - tot_address) <= reach:
                try:
                    (p, _s, _t), (q, _u, _v) = self.place(other)
                except Unpaired:
                    continue
                if q - p == b - a:
                    return True
        return sum(self.votes[tot_address].values()) > 1

    def beside(self, tot_address, reach=0x20):
        """An operand no aligned instruction has, or that has no clear counterpart: between two
        learned neighbours of the same records that agree on the distance and the strides."""
        found = {}
        for side in (-1, 1):
            for step in range(1, reach):
                near = tot_address + side * step
                if near in self.votes:
                    try:
                        t, m = self.place(near)
                    except Unpaired:
                        continue
                    found[side] = (m[0] - t[0], t[2], m[2])
                    break
        if len(found) != 2 or found[-1][0] != found[1][0]:
            raise Unpaired('0x%x: no agreeing neighbours: %s' % (tot_address, found))
        distance, t, m = found[-1] if len(found[-1][1]) <= len(found[1][1]) else found[1]
        return (tot_address, 1, t), (tot_address + distance, 1, m)

    def closure(self, tot_entry, mge_entry, depth):
        """Align a routine and the callees its alignment pairs, `depth` calls deep."""
        level = [(tot_entry, mge_entry)]
        done = []
        for _ in range(depth + 1):
            following = []
            for key in level:
                if key in done:
                    continue
                done.append(key)
                following += self.align(*key)['callees']
            level = following
        return [self.routines[k] for k in done]

    def at(self, tot_address):
        """The MGE address that stands where ToT's code has `tot_address`."""
        found = self.globals.get(tot_address)
        if not found:
            raise Unpaired('0x%x is not an operand of an aligned ToT instruction' % tot_address)
        if len(found) > 1:
            raise Unpaired('0x%x aligns with %s' % (tot_address, ', '.join(map(hex, sorted(found)))))
        return next(iter(found))

    def callee(self, tot_address):
        found = self.calls.get(tot_address, set())
        if len(found) != 1:
            raise Unpaired('call 0x%x aligns with %s' % (tot_address, sorted(map(hex, found))))
        return next(iter(found))


def summary(row):
    """The part of an alignment that goes into a record: counts and the first changes, no listing."""
    return {'tot': row['tot'], 'mge': row['mge'], 'tot_instructions': row['tot_instructions'],
            'mge_instructions': row['mge_instructions'], 'equal_instructions': row['equal_instructions'],
            'changed_places': len(row['changes'])}


def open_pair(tot_path=None, mge_path=None):
    return Pair(Native(tot_path or os.path.join(os.environ['CIVTOT_HOME'], 'civ2.bak'), 'tot'),
                Native(mge_path or os.path.join(os.environ['CIVMGE_HOME'], 'civ2.exe'), 'mge'))


class _Synthetic(Native):
    """A Native over hand-written bytes: one code page and one data page, no executable."""

    def __init__(self, label, base, code):
        self.label, self.base, self.size = label, base, 0x2000
        self.data = code.ljust(0x1000, b'\xcc') + bytes(0x1000)
        self.sections = [('.text', 0, 0x1000, 0, 0x1000), ('.data', 0x1000, 0x1000, 0x1000, 0x1000)]
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        self.md.detail = True
        self._functions, self.pristine = {}, None
        self.uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_32)
        self.uc.mem_map(base, self.size)
        self.uc.mem_write(base, self.data)
        self.uc.mem_map(switch.STACK, 0x20000)
        self.uc.mem_map(SENTINEL, 0x1000)
        self.uc.mem_map(SCRATCH, SCRATCH_SIZE)
        self.uc.mem_map(0, 0x1000)


def self_test():
    """The alignment, the refusal of an ambiguous operand and the run, on authored bytes."""
    def body(data, limit, pad=b''):
        # mov eax,[data]; cmp eax,limit; jl +5; mov eax,limit; ret
        return (pad + b'\xa1' + struct.pack('<I', data) + b'\x83\xf8' + bytes([limit]) + b'\x7c\x05\xb8'
                + struct.pack('<I', limit) + b'\xc3')
    t, m = _Synthetic('tot', 0x400000, body(0x401010, 9)), _Synthetic('mge', 0x500000, b'\x90' * 7 + body(0x501020, 9))
    p = Pair(t, m)
    row = p.align(0x400000, 0x500007)
    assert row['equal_instructions'] == row['tot_instructions'] == 5 and not row['changes']
    assert p.at(0x401010) == 0x501020
    for value in (3, 12):
        t.put(0x401010, value)
        m.put(p.at(0x401010), value)
        assert t.run(0x400000) == m.run(0x500007) == min(value, 9)
    seen = []
    t.run(0x400000, watch={0x400000: lambda n, argument: seen.append(1)})     # after a run without the hook
    assert seen == [1] and t.run(0x400000, replace={0x400000: lambda *_: 77}) == 77
    changed = Pair(t, _Synthetic('mge', 0x500000, body(0x501020, 8))).align(0x400000, 0x500000)
    assert changed['equal_instructions'] == 3 and len(changed['changes']) == 2, changed
    p.globals[0x401010][0x501024] = [(0, 0)]
    for address in (0x401010, 0x401999):
        try:
            p.at(address)
        except Unpaired:
            continue
        raise AssertionError('0x%x must not have a counterpart' % address)
    try:
        t.run(0x400000, count=1)
    except RuntimeError:
        pass
    else:
        raise AssertionError('an unfinished run must not return a value')


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('entries', nargs='*', type=lambda v: int(v, 16))
    ap.add_argument('--self-test', action='store_true')
    ap.add_argument('--diff', action='store_true', help='print the instructions that do not align')
    ap.add_argument('--closure', type=int, default=0)
    args = ap.parse_args(argv)
    if capstone is None:
        print('edition_pair_check: unicorn and capstone are needed; see docs/environment.md', file=sys.stderr)
        return 2
    if args.self_test:
        self_test()
        print('ok    edition_pair_check self-test')
        return 0
    if len(args.entries) != 2:
        ap.error('give one ToT and one MGE entry, or --self-test')
    pair = open_pair()
    for row in pair.closure(*args.entries, args.closure):
        print('%s %s: ToT %d, MGE %d, equal %d, changed places %d' % (
            row['tot'], row['mge'], row['tot_instructions'], row['mge_instructions'],
            row['equal_instructions'], len(row['changes'])))
        if args.diff:
            for change in row['changes']:
                print('   ToT', ' | '.join(change['tot']) or '-')
                print('   MGE', ' | '.join(change['mge']) or '-')
    return 0


if __name__ == '__main__':
    sys.exit(main())
