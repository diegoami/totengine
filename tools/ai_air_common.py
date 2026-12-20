#!/usr/bin/env python3
"""Shared pieces of the AI air-unit probes (#114): the function `0x50d562` of the unpatched civ2.bak.

`0x50d562(unit, type, &x, &y, role, &mission, own distance, landmass, -0x158)` is the unit AI's air-unit routine,
one function of 1,705 instructions that the unit AI `0x50ee31` calls from `0x50fdc0` (air units, `-0x144 == 1`) and
answers -2 (the unit is done), -1 (the unit went home or has nothing to do) or a direction 0..7. Each air probe
enters it at the function start or at a block entry from a frame of its own: the frame sits where the base harness
puts it (`EBP = 0x10EFFC`, locals below, the nine arguments at `[EBP + 8 + 4 * k]`, pointer targets at
`ARGS + ...`), and stops at the next block or at the epilogue `0x50ee2c`, where `eax` holds the answer.

Everything the routine calls runs natively except the go-home routine `0x4a3a6f` (350 instructions, `engine::go_home`),
which is logged (`home:unit`) and answered 0, and the go-to `0x505b1f`, which is logged as in the ring probes.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ai_ring_common as rc  # noqa: E402
import unit_ai_prologue_b_check as ub  # noqa: E402

EPILOGUE = 0x50EE2C
HOME = 0x4A3A6F
ARGS = 0x10F200  # the pointer targets: x, y and the mission byte
X, Y, MISSION = ARGS, ARGS + 4, ARGS + 8


class Original(rc.Original):
    """The ring harness with the air routine's go-home logged and the answer read at a stop."""

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.cpu.hook_add(UC_HOOK_CODE, self._home, begin=HOME, end=HOME)
        self.answer = None

    def _home(self, cpu, _address, _size, _):
        self.log.append(f"home:{self._arg(cpu, 1)}")
        self._return(cpu, 0)

    def _stop(self, cpu, address, size, user):
        from unicorn.x86_const import UC_X86_REG_EAX
        value = cpu.reg_read(UC_X86_REG_EAX) & 0xFFFFFFFF
        self.answer = value - (1 << 32) if value & 0x80000000 else value
        super()._stop(cpu, address, size, user)

    def run_air(self, args, locals_, at=None):
        """Run the routine's code from `at` (default: its first instruction, as a call with `args`)."""
        from unicorn.x86_const import UC_X86_REG_EBP, UC_X86_REG_ESP
        self.log = []
        self.rand_i = 0
        self.stop_at, self.calls, self.moves, self.writes, self.answer = None, [], None, {}, None
        self.cpu.mem_write(0x10E000, bytes(0x1000))
        import struct
        self.cpu.mem_write(ub.EBP - ub.FRAME, struct.pack("<I", ub.SENTINEL) * (ub.FRAME // 4))
        for offset, value in locals_.items():
            self.w(ub.EBP - offset, value, "<i")
        for k, value in enumerate(args):
            self.w(ub.EBP + 8 + 4 * k, value, "<i")
        self.cpu.reg_write(UC_X86_REG_EBP, ub.EBP)
        self.cpu.reg_write(UC_X86_REG_ESP, ub.EBP - ub.FRAME - 0x100)
        self.cpu.emu_start(at or self.ENTRY, 0, count=2_000_000)
        assert self.stop_at, "the air routine left through an unknown exit"
        return self.stop_at
