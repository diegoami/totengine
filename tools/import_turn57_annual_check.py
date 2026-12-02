#!/usr/bin/env python3
"""Measure the prepared Original turn-57 annual movement refresh.

Prepare the Original callback from the schema-67 all-Skip round close.
Restore the pinned landmass table and quiet arrival notifications.
The engine supplies the preceding opponent orders.
"""
import argparse
import json
import os
from pathlib import Path
from collections import Counter
import hashlib
import struct
from unicorn import UC_HOOK_CODE
from unicorn.x86_const import UC_X86_REG_ESP
from import_turn_start_refresh_check import DRAW

from import_event_tail_check import digest
from import_phase_check import CIV, STRIDE, read
from import_round_close_check import ENTRY, prepare_round
from import_turn50_civ5_pair_check import engine_boundary
from import_turn51_civ7_stack_check import install_civ7_boundary
from import_turn52_round_close_check import unit_changes
from import_turn53_opening_check import boundary_identity
from import_turn_start_refresh_check import capture, differences, run_hooked
from import_unit_setup_check import UNIT_RECORDS
from totctl import parse_rules, walk_save_bytes


def explored(data, viewer):
    return sum(bool(mask & (1 << viewer)) for mask in data["tiles"][4::6])


def capture_annual(original, viewer, city_region, rules, names, state, landmass_table):
    turn = state["turn"]
    area, caches, units, cities = install_civ7_boundary(
        original, viewer, city_region, rules, names, state, active_civ=8, turn=turn)
    cpu = original.cpu
    original.write(0x607655, viewer, "<B")
    table_address = 0x61BCA8
    prepared_table = bytes(cpu.mem_read(table_address, len(landmass_table)))
    cpu.mem_write(table_address, landmass_table)
    original.write(0x6031B8, 1, "<I")
    before = capture(original, caches, area)
    before_count = read(original, 0x607666, "<h")
    civ_before = bytes(cpu.mem_read(CIV, 8 * STRIDE))
    returns = Counter()
    def trace_draw(cpu, _address, _size, _data):
        addr = read(original, cpu.reg_read(UC_X86_REG_ESP), "<I")
        returns[f"{addr:08x}"] += 1
    hook = cpu.hook_add(UC_HOOK_CODE, trace_draw, begin=DRAW, end=DRAW)
    try:
        writes, draws, stopped, completed = run_hooked(
            original, cpu, ENTRY, 0xffffffff, area, viewer, stop_on_tiles=False)
    finally:
        cpu.hook_del(hook)
    assert sum(returns.values()) == len(draws)
    after = capture(original, caches, area)
    native_units = bytes(cpu.mem_read(UNIT_RECORDS, len(units)))
    changes = unit_changes(units, native_units)
    after_count = read(original, 0x607666, "<h")
    extra_units = [list(cpu.mem_read(UNIT_RECORDS + 40 * i, 40))
                   for i in range(before_count, after_count)]
    assert completed and not stopped and read(original, 0x607648, "<h") == turn + 1
    return {
        "engine_boundary": boundary_identity(state),
        "native_unit_changes": changes, "native_unit_write_count": len(writes),
        "native_crt_draw_count": len(draws),
        "native_crt_return_addresses": dict(sorted(returns.items())),
        "native_crt_draws_sha256": hashlib.sha256(struct.pack(f"<{len(draws)}I", *draws)).hexdigest(), "native_crt_after": after["crt"],
        "unit_extent": [before_count, after_count],
        "prepared_landmass_sha256": digest(prepared_table),
        "captured_landmass_sha256": digest(landmass_table),
        "changed_landmass_words": sum(
            prepared_table[i+4:i+6] != landmass_table[i+4:i+6]
            for i in range(0, len(landmass_table), 40)) ,
        "extra_units": extra_units,
        "tile_changes": differences(before["tiles"], after["tiles"]),
        "cache_changes": [[seat, *change] for seat, (old, new) in enumerate(
            zip(before["caches"], after["caches"], strict=True), 1)
            for change in differences(old, new)],
        "civ_record_changes": [[off // STRIDE, off % STRIDE, old, new]
                               for off, old, new in differences(civ_before, bytes(cpu.mem_read(CIV, 8 * STRIDE)))],
        "viewer_explored_tiles": explored(after, viewer),
        "surface_and_memories_unchanged": before["tiles"] == after["tiles"] and before["caches"] == after["caches"],
        "city_records_unchanged": bytes(cpu.mem_read(city_region[0], len(cities))) == cities,
    }


def measure_annual(original, viewer, city_region, rules, names, state, landmass_table):
    assert state["turn"] == 56
    result = capture_annual(original, viewer, city_region, rules, names, state, landmass_table)
    assert result["unit_extent"] == [44, 44]
    assert (result["native_crt_draw_count"], result["native_crt_after"]) == (1, 0x6B691A11)
    assert result["native_crt_return_addresses"] == {"0046ec27": 1}
    assert result["native_unit_changes"] == [[slot, 10, cost, 0] for slot, cost in [
        (6, 3), (7, 6), (8, 7), (9, 3), (18, 3), (26, 3),
        (28, 3), (33, 6), (35, 9), (36, 3), (42, 6),
    ]]
    assert result["surface_and_memories_unchanged"] and result["city_records_unchanged"]
    assert result["viewer_explored_tiles"] == 60
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn56-civ7-east.json").read_text())
    annual = json.loads((evidence / "import-round-close.json").read_text())
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    assert digest(binary) == prior["binary_sha256"] == annual["binary_sha256"]
    for role in ("source", "rules", "city_names"):
        item = prior[role]
        assert digest((home / item["path"]).read_bytes()) == item["sha256"]
    rules = parse_rules(home / prior["rules"]["path"])
    names = (home / prior["city_names"]["path"]).read_bytes().splitlines()
    saved_bytes = (home / prior["source"]["path"]).read_bytes()
    region = walk_save_bytes(saved_bytes)["sections_derived"]["blob_10240"]
    offset, size = region["offset"], region["size"]
    landmass_table = saved_bytes[offset:offset+size]
    assert len(landmass_table) == 10240
    state = engine_boundary(
        root, "human::staged_round::tests::installed_turn56_civ7_east_keeps_saved_observation",
        "TOTENGINE_TURN57_ANNUAL_EVIDENCE",
    )
    prepared, measurement = prepare_round(
        home, binary, prior["source"]["path"], rules,
        lambda original, viewer, city: measure_annual(original, viewer, city, rules, names, state, landmass_table))
    assert prepared["annual_update"] == annual["annual_update"]
    report = {"schema": 1, **{key: prior[key] for key in ("binary_sha256", "source", "rules", "city_names")}, **measurement, "scope": __doc__.strip()}
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
