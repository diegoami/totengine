#!/usr/bin/env python3
"""Compare civ 2's native turn-start callback with the schema-35 city pass.

The prepared native callback receives the replay surface, memories, records,
city counts, treaty rows, technologies and CRT. One case uses the saved city
records, and the control supplies the engine's food, shield and build values
for city 8. The engine's economy and native AI planning are separate here.
Other native civ and AI caches and allocation serials come from preparation.
"""
import argparse
import json
import os
from pathlib import Path

from unicorn import UC_HOOK_CODE

from import_event_tail_check import digest
from import_phase_check import read
from import_round_close_check import prepare_round
from import_round_handoff_check import CITY_PHASE
from import_turn50_civ5_pair_check import engine_boundary
from import_turn51_civ7_stack_check import boundary_hashes, install_civ7_boundary
from import_turn52_round_close_check import unit_changes
from import_turn_start_refresh_check import DRAW, TURN_START, capture, differences, run_hooked
from import_unit_setup_check import UNIT_RECORDS
from totctl import parse_rules


AFTER_CITY_PASS = 0x472743


def city_boxes(raw, slot):
    record = raw[92 * slot:92 * (slot + 1)]
    return [slot, int.from_bytes(record[28:30], "little"),
            int.from_bytes(record[30:32], "little"),
            int.from_bytes(record[59:60], "little", signed=True)]


def measure(original, viewer, city_region, rules, names, boundary, *, city8_world_boxes=False):
    state, engine = boundary["before"], boundary["after"]
    assert (state["turn"], state["active"], engine["turn"], engine["active"]) == (52, 2, 52, 2)
    area, caches, units, cities = install_civ7_boundary(
        original, viewer, city_region, rules, names, state, active_civ=2, turn=52)
    cpu = original.cpu
    if city8_world_boxes:
        _, food, shield, build = next(row for row in boundary["world_city_boxes_before"] if row[0] == 8)
        record = city_region[0] + 8 * 92
        original.write(record + 28, food, "<H")
        original.write(record + 30, shield, "<H")
        original.write(record + 59, build, "<b")
        cities = bytes(cpu.mem_read(city_region[0], len(cities)))

    before = capture(original, caches, area)
    events = []
    city_pass_end = []

    def trace(_, pc, *_args):
        sp = cpu.reg_read(original.sp)
        if pc == AFTER_CITY_PASS:
            city_pass_end.append((
                bytes(cpu.mem_read(UNIT_RECORDS, len(units))),
                bytes(cpu.mem_read(city_region[0], len(cities))),
                capture(original, caches, area),
            ))
        elif pc == CITY_PHASE:
            slot = read(original, sp + 4, "<i")
            record = city_region[0] + 92 * slot
            slot_zero_live = read(original, UNIT_RECORDS + 30, "<I") != 0
            events.append(["city", slot, read(original, record + 28, "<H"),
                           read(original, record + 30, "<H"), read(original, record + 59, "<b"),
                           slot_zero_live])
        else:
            events.append(["draw", f"{read(original, sp, '<I'):08x}"])

    hooks = [cpu.hook_add(UC_HOOK_CODE, trace, begin=pc, end=pc) for pc in (DRAW, CITY_PHASE, AFTER_CITY_PASS)]
    try:
        _, draws, stopped, completed = run_hooked(
            original, cpu, TURN_START, 2, area, viewer, stop_on_tiles=False)
    finally:
        for hook in hooks:
            cpu.hook_del(hook)
    after = capture(original, caches, area)
    native_units = bytes(cpu.mem_read(UNIT_RECORDS, len(units)))
    native_cities = bytes(cpu.mem_read(city_region[0], len(cities)))
    city_changes = [[offset // 92, offset % 92, old, new]
                    for offset, old, new in differences(cities, native_cities)]
    seen = [sum(bool(mask & (1 << viewer)) for mask in view["tiles"][4::6])
            for view in (before, after)]
    assert completed and not stopped and seen == [60, 60]
    assert before["caches"][viewer - 1] == after["caches"][viewer - 1]
    assert engine["crt"] == state["crt"] == 0xED499FD7
    assert engine["crt_draws"] == state["crt_draws"]
    assert all(engine[key] == state[key] for key in ("units", "cities", "tiles", "memory"))
    assert [row[1] for row in events if row[0] == "city"] == [11, 8, 3]
    assert [row[1] for row in events if row[0] == "draw"] == ["005294cf", "005294f3"]
    assert draws == [0xED499FD7, 0xA643DB3E]
    (city_units, city_records, city_surface), = city_pass_end
    assert city_surface["crt"] == before["crt"]
    native_records = (native_units[i:i + 40] for i in range(0, len(units), 40))
    births = [
        [slot, int.from_bytes(raw[:2], "little"), int.from_bytes(raw[2:4], "little"),
         raw[8], raw[9], raw[18]]
        for slot, raw in enumerate(native_records)
        if not any(units[slot * 40 + 30:slot * 40 + 34]) and any(raw[30:34])
    ]
    slot_zero_live = [row[-1] for row in events if row[0] == "city"]
    if city8_world_boxes:
        assert not births and slot_zero_live == [False, False, False]
    else:
        assert births == [[0, 63, 31, 15, 2, 8]] and slot_zero_live == [False, False, True]
        assert len(unit_changes(units, native_units)) == 41 and len(city_changes) == 24
    return {
        "entry": f"{TURN_START:08x}", "trace": events,
        "after_city_pass": {
            "unit_changed_bytes": len(differences(units, city_units)),
            "city_changed_bytes": len(differences(cities, city_records)),
            "tile_changed_bytes": len(differences(before["tiles"], city_surface["tiles"])),
            "crt": city_surface["crt"],
        },
        "unit_changes": unit_changes(units, native_units),
        "city_changes": city_changes,
        "city_boxes_after": [city_boxes(native_cities, slot) for slot in (3, 8, 11)],
        "tile_changes": differences(before["tiles"], after["tiles"]),
        "births": births,
        "crt_draws": draws, "crt_after": after["crt"],
        "viewer_explored_tiles": seen, "viewer_memory_unchanged": True,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn52-round-close.json").read_text())
    annual = json.loads((evidence / "import-round-close.json").read_text())
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    assert digest(binary) == prior["binary_sha256"] == annual["binary_sha256"]
    for role in ("source", "rules", "city_names"):
        item = prior[role]
        assert digest((home / item["path"]).read_bytes()) == item["sha256"]
    rules = parse_rules(home / prior["rules"]["path"])
    names = (home / prior["city_names"]["path"]).read_bytes().splitlines()
    boundary = engine_boundary(
        root, "human::staged_round::tests::installed_turn52_round_close_refreshes_saved_movement",
        "TOTENGINE_TURN52_CIV2_PASS_EVIDENCE",
    )
    cases = {}
    for key, control in [("saved_records", False), ("city8_world_boxes", True)]:
        prepared, cases[key] = prepare_round(
            home, binary, prior["source"]["path"], rules,
            lambda original, viewer, city: measure(
                original, viewer, city, rules, names, boundary, city8_world_boxes=control),
        )
        assert prepared["annual_update"] == annual["annual_update"]
    state = boundary["before"]
    units = b"".join(map(bytes, state["units"]))
    cities = b"".join(map(bytes, state["cities"]))
    report = {
        "schema": 1, **{key: prior[key] for key in ("binary_sha256", "source", "rules", "city_names")},
        "engine_boundary": boundary_hashes(state, units, cities),
        "engine_pass": {
            "saved_city_boxes": [city_boxes(cities, slot) for slot in (3, 8, 11)],
            "world_city_boxes_before": boundary["world_city_boxes_before"],
            "world_city_boxes_after": boundary["world_city_boxes_after"],
            "saved_surface_memories_and_records_unchanged": True, "crt_draws": 0,
        },
        **cases, "scope": __doc__.strip(),
    }
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
