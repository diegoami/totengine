#!/usr/bin/env python3
"""Sample the unpatched ToT unit AI's settler paths on generated campaigns.

Reuses the E2 world export and Unicorn runner. The probe observes commands
from the first instruction through the return, with city founding, join
removal and UI boundaries recorded as calls. It also captures the inputs
and outputs at the existing Rust rest-head kernel's boundary.
"""

from collections import Counter
import json

import ai_land_whole_check as land
import sea_transport_check as sea
from unicorn.x86_const import UC_X86_REG_EBP

REST_HEAD, REST_SITE, PRESET_FOUND = 0x510EE4, 0x5110D3, 0x51B224
JOIN, JOIN_EXITS = 0x51890D, (0x51B0D5, 0x51B0DA, 0x518A71)
FOUND, REMOVE, REFRESH, REDRAW = 0x4A3201, 0x56C652, 0x4EE094, 0x467C89
# Address: (label, stack arguments, return value, callee cleanup bytes)
BOUNDARIES = {
    FOUND: ("found-city", 3, 1, 0),
    REMOVE: ("remove-unit", 2, 0, 0),
    REFRESH: ("refresh-city", 1, 0, 4),
    REDRAW: ("redraw", 5, 0, 0),
}
MARKERS = (
    0x511491, 0x516A6E, 0x516D97, 0x517000, 0x517352, 0x5177F4,
    0x51B0D5, 0x51B0DA, 0x51B210, 0x51B215, 0x51B21A, PRESET_FOUND,
)
HEADER = land.HEADER.replace("tools/ai_land_whole_check.py", "tools/ai_settler_whole_check.py") + (
    "# Settler rows also watch the mover's wait counter and city sizes.\n"
    "# | rest head (role,nearest-dist,nearest-landmass,civ-cities,tile-bytes,exit,role5,type-role5,tile-value)\n"
    "# | join (role5,landmass,own-landmass,own-dist,own-slot,count,limit,home,city-x,city-y,before,exit,after>calls) | cities before\n"
)


class Original(land.Original):
    tracked = {
        **land.TRACKED,
        **{address: values[:2] for address, values in BOUNDARIES.items()},
        0x56CF7A: ("work-value", 4),
        0x573090: ("job-planner", 2),
    }
    markers = (*land.BLOCKS, *MARKERS)

    def track_call(self, cpu, address, size, state):
        super().track_call(cpu, address, size, state)
        if address in BOUNDARIES:
            _, _, answer, pop = BOUNDARIES[address]
            self._return(cpu, answer, pop)

    def local(self, offset):
        return self.r(self.cpu.reg_read(UC_X86_REG_EBP) - offset, "<i")

    def marker(self, cpu, address, size, state):
        super().marker(cpu, address, size, state)
        if address == REST_HEAD:
            assert self.head is None
            self.head = [self.local(offset) for offset in (0xE0, 0x178, 0x100)]
            civ = self.local(0x180)
            self.head.append(self.r(0x5F6910 + land.CIV_STRIDE * civ, "<h"))
            x, y = self.local(0xD0), self.local(0xE4)
            width = self.r(sea.MAP_W, "<h")
            tile = sea.TILE_BASE + 6 * (y * (width // 2) + x // 2)
            self.head.append(bytes(self.cpu.mem_read(tile, 6)).hex())
        if address in (REST_SITE, PRESET_FOUND):
            assert len(self.head) == 5
            self.head.append(f"{address:x}")
            self.head += [self.local(offset) for offset in (0x150, 0x154, 0x34)]

        if address == JOIN:
            assert self.join is None
            self.join = [self.local(offset) for offset in (0x150, 0xFC, 0x54, 0x38, 0x3C)]
            civ, region, city = self.local(0x180), self.join[1], self.join[4]
            self.join += [self.r(0x5F6E70 + land.CIV_STRIDE * civ + region, "<B"),
                          self.r(0x61BCAA + 40 * region, "<h"),
                          self.r(sea.UNITS + 40 * self.local(0x168) + 0x12, "<B")]
            base = sea.CITIES + 92 * city
            self.join += [self.r(base + off, fmt) if city >= 0 else 0
                          for off, fmt in ((0, "<h"), (2, "<h"), (0x0B, "<B"))]
            self.join_call_index = len(self.calls)
        if address in JOIN_EXITS and self.join is not None:
            assert len(self.join) == 11
            city = self.join[4]
            size = self.r(sea.CITIES + 92 * city + 0x0B, "<B") if city >= 0 else 0
            self.join += [f"{address:x}", size]
            self.join_calls = [call for call in self.calls[self.join_call_index:]
                               if call.split(":", 1)[0] in ("remove-unit", "refresh-city", "goto")]

    def watched(self, civ, slot, slots):
        fields = super().watched(civ, slot, slots)
        fields.append(("wait", sea.UNITS + 40 * slot + 0x10, 1))
        city_slots = self.r(sea.CITY_COUNT, "<h")
        self.cities = 0
        for city in range(city_slots):
            base = sea.CITIES + 92 * city
            self.cities += self.r(base + 0x56, "<I") != 0
            fields.append((f"city-{city}", base + 0x0B, 1))
        return fields

    def run(self, overlays, key, civ, slot, slots):
        self.head = None
        self.join = None
        row, answer, record = super().run(overlays, key, civ, slot, slots)
        assert self.role == 5, (key, self.role)
        assert self.head is None or len(self.head) == 9, (key, self.head)
        assert self.join is None or len(self.join) == 13, (key, self.join)
        head = "-" if self.head is None else land.csv(self.head)
        join = "-" if self.join is None else f"{land.csv(self.join)}>{';'.join(self.join_calls) or '-'}"
        return f"{row} | {head} | {join} | {self.cities}", answer, record


def build(binary, image):
    vectors, raw_report = land.build(binary, image, Original, HEADER)
    report = json.loads(raw_report)
    roles = Counter()
    cities = {}
    for row in vectors.splitlines():
        if row.startswith("#"):
            continue
        result, _, _, head, _, count = row.split(" | ")
        snapshot = result.split(" ", 1)[0].split(":")[0]
        if snapshot in cities:
            assert cities[snapshot] == int(count)
        cities[snapshot] = int(count)
        roles[head.split(",", 1)[0]] += 1
    report["effective_roles_at_rest_head"] = dict(roles)
    report["cities_at_sampled_turns"] = cities
    report["stubbed"].update({
        f"0x{addr:x}": {"name": name, "return": answer, "callee_cleanup": pop,
                       "calls": report["tracked_calls"].get(name, 0)}
        for addr, (name, _, answer, pop) in BOUNDARIES.items()
    })
    return vectors, json.dumps(report, indent=2, sort_keys=True) + "\n"


if __name__ == "__main__":
    land.run_cli(__doc__, "ai-settler-whole", "export_settler_whole_campaign_worlds",
                 "TOTENGINE_E4_EXPORT", build)
