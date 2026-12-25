#!/usr/bin/env python3
"""Probe the ToT role-6 land decision inside the original unit AI."""

from collections import Counter
import json

import ai_land_whole_check as land
import sea_transport_check as sea
from unicorn import UC_HOOK_CODE, UC_HOOK_MEM_WRITE
from unicorn.x86_const import UC_X86_REG_EBP

ENTRY, REMOVE = 0x50FE86, 0x56C652
ADVISOR, ADVISOR_RETURN = 0x5537C9, 0x553A0D
EXITS = (0x51B242, 0x51B247, 0x51B24C, 0x51B251, 0x51B25B)
CONTEXTS = 12
HEADER = land.HEADER.replace(
    "tools/ai_land_whole_check.py", "tools/ai_diplomat_whole_check.py"
).replace("seed/turn:slot", "case:slot") + (
    "# | role-6 input (mover-landmass,city-extent) | section exit | frame writes (offset=dword, hex)\n"
    "# | section exit record (orders,mission,goto-x,goto-y) | section effects | native advisor returns\n"
    "# All rows are directed overlays on a generated surface start.\n"
)


class Original(land.Original):
    tracked = {**land.TRACKED, REMOVE: ("remove-unit", 2), ADVISOR: ("advisor", 1)}
    markers = tuple(sorted(set((*land.BLOCKS, ENTRY, *EXITS))))

    def __init__(self, binary):
        super().__init__(binary)
        self.cpu.hook_add(UC_HOOK_MEM_WRITE, self.frame_write, begin=0x10C000, end=0x10EFFF)
        self.cpu.hook_add(UC_HOOK_CODE, self.advisor_return, begin=ADVISOR_RETURN, end=ADVISOR_RETURN)
        self.cpu.ctl_flush_tb()

    def advisor_return(self, _cpu, _address, _size, _):
        assert self.entry is not None and self.exit is None, "advisor outside the diplomat block"
        self.advisor_answers.append(self.signed(self.ax))

    def track_call(self, cpu, address, size, state):
        super().track_call(cpu, address, size, state)
        if address == REMOVE:
            assert self.entry is not None and self.exit is None, "removal outside the diplomat block"
            self._return(cpu, 0)

    def mover_inputs(self, slot):
        base = sea.UNITS + 40 * slot
        return tuple(self.r(base + off, fmt) for off, fmt in (
            (0, "<h"), (2, "<h"), (8, "<B"), (9, "<B"), (0x11, "<B"), (0x12, "<B"),
            (0x14, "<h"), (0x16, "<h"),
        ))

    def watched(self, civ, slot, slots):
        self.initial_mover = self.mover_inputs(slot)
        return super().watched(civ, slot, slots)

    def marker(self, cpu, address, size, state):
        super().marker(cpu, address, size, state)
        if address == ENTRY:
            assert self.entry is None
            self.frame_base = cpu.reg_read(UC_X86_REG_EBP)

            def local(offset):
                return self.r(self.frame_base - offset, "<i")

            assert local(0xE0) == 6 and local(0x168) == self.slot
            assert self.mover_inputs(self.slot) == self.initial_mover
            self.entry = (local(0xFC), self.r(sea.CITY_COUNT, "<h"))
            self.call_start = len(self.calls)
        elif address in EXITS and self.entry is not None and self.exit is None:
            assert not self.random, "unexpected draw before the diplomat exit"
            self.exit = address
            base = sea.UNITS + 40 * self.slot
            self.after = [self.r(base + off, fmt) for off, fmt in (
                (0x11, "<B"), (0x0E, "<B"), (0x14, "<h"), (0x16, "<h"),
            )]
            self.effects = self.calls[self.call_start:]

    def frame_write(self, _cpu, _access, address, size, value, _):
        if self.entry is not None and self.exit is None and size == 4:
            offset = self.frame_base - address
            if 0 < offset <= 0x1A0 and offset % 4 == 0:
                self.writes[offset] = value & 0xFFFFFFFF

    def run(self, overlays, key, civ, slot, slots):
        self.slot = slot
        self.entry = self.exit = None
        self.writes = {}
        self.advisor_answers = []
        row, answer, record = super().run(overlays, key, civ, slot, slots)
        assert self.role == 6 and self.entry is not None and self.exit is not None, key
        assert not any(call.startswith(("stub-", "capture-stack:")) for call in self.calls), key
        assert all(call.startswith(("goto:", "remove-unit:", "advisor:")) for call in self.effects), (
            key, self.effects
        )
        assert self.advisor_answers == [0] * self.effects.count(f"advisor:{civ}"), (
            key, self.advisor_answers, self.effects
        )
        writes = ",".join(f"{off:x}={value:x}" for off, value in sorted(self.writes.items()))
        row += f" | {land.csv(self.entry)} | {self.exit:x} | {writes or '-'}"
        row += f" | {land.csv(self.after)} | {';'.join(self.effects) or '-'}"
        row += f" | {land.csv(self.advisor_answers) or '-'}"
        return row, answer, record


def build(binary, image):
    vectors, raw_report = land.build(binary, image, Original, HEADER, expected_contexts=CONTEXTS)
    report = json.loads(raw_report)
    report.pop("campaign_snapshots")
    exits, advisors = Counter(), Counter()
    for row in vectors.splitlines():
        if not row.startswith("#"):
            fields = row.split(" | ")
            exits[fields[4]] += 1
            if fields[8] != "-":
                advisors.update(fields[8].split(","))
    assert set(exits) == {f"{address:x}" for address in EXITS}, exits
    report["section_entry"] = f"0x{ENTRY:x}"
    report["section_exits"] = dict(exits)
    report["advisor_returns"] = dict(advisors)
    report["draws_through_section_exit"] = 0
    report["fixture"] = {
        "map_seed": 3, "map_dimensions": [40, 30], "starting_civilizations": 4,
        "directed_overlays": CONTEXTS, "natural_campaign_cases": 0,
    }
    report["stubbed"]["remove-unit"] = "0x56c652; record slot and reason, return 0 without deleting the unit"
    return vectors, json.dumps(report, indent=2, sort_keys=True) + "\n"


if __name__ == "__main__":
    land.run_cli(__doc__, "ai-diplomat-whole", "export_diplomat_whole_cases",
                 "TOTENGINE_E8_DIPLOMAT_EXPORT", build, expected_contexts=CONTEXTS)
