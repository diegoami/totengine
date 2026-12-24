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

    # --- running --------------------------------------------------------
    def freeze(self):
        """Remember the mapped image, so that every context starts from the same memory."""
        self.pristine = bytes(self.uc.mem_read(self.base, self.size))

    def reset(self):
        if self.pristine is None:
            self.freeze()
        self.uc.mem_write(self.base, self.pristine)
        self.uc.mem_write(SCRATCH, bytes(SCRATCH_SIZE))
        self.uc.mem_write(switch.STACK, bytes(0x20000))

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
        hooks = [self.uc.hook_add(UC_HOOK_MEM_UNMAPPED, on_bad)]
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
            raise RuntimeError('%s: 0x%x stopped at 0x%x: %s %s' % (
                self.label, entry, self.uc.reg_read(UC_X86_REG_EIP), error, failure)) from error
        finally:
            for hook in hooks:
                self.uc.hook_del(hook)
        if raised:
            raise raised[0]
        at = self.uc.reg_read(UC_X86_REG_EIP)
        if stopped[0] is None and at != SENTINEL:
            raise RuntimeError('%s: 0x%x did not return within %d instructions (at 0x%x)' % (
                self.label, entry, count, at))
        self.stopped = stopped[0]
        return switch.s32(self.uc.reg_read(UC_X86_REG_EAX))


class Pair:
    """The correspondence of operands and callees found in any number of routine pairs."""

    def __init__(self, tot, mge):
        self.tot, self.mge = tot, mge
        self.globals, self.calls, self.routines = {}, {}, {}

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
