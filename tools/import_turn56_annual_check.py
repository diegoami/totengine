#!/usr/bin/env python3
"""Measure the prepared Original turn-56 annual update and naval arrival.

Replay schema 62 to the round-close boundary. Run the native callback
with the ordinary preparation and with the pinned save’s landmass table
restored. Quiet arrival notifications apply to both cases.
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
from import_opponent_combat_view_check import run_attack
from import_phase_check import CIV, STRIDE, read
from import_round_close_check import ENTRY, prepare_round
from import_turn50_civ5_pair_check import engine_boundary
from import_turn51_civ7_stack_check import install_civ7_boundary
from import_turn52_round_close_check import unit_changes
from import_turn53_opening_check import boundary_identity, records
from import_turn_start_refresh_check import capture, differences, run_hooked
from import_unit_setup_check import UNIT_RECORDS
from totctl import parse_rules, walk_save_bytes


def explored(data, viewer):
    return sum(bool(mask & (1 << viewer)) for mask in data["tiles"][4::6])


def measure_annual(original, viewer, city_region, rules, names, state, landmass_table, *, restore_table):
    area, caches, units, cities = install_civ7_boundary(
        original, viewer, city_region, rules, names, state, active_civ=8, turn=55)
    cpu = original.cpu
    original.write(0x607655, viewer, "<B")
    table_address = 0x61BCA8
    prepared_table = bytes(cpu.mem_read(table_address, len(landmass_table)))
    if restore_table:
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
    assert completed and not stopped and read(original, 0x607648, "<h") == 56
    if restore_table:
        assert (len(draws), after["crt"]) == (4, 0x27A2F00C)
        assert before_count == after_count == 43
        assert tuple(read(original, UNIT_RECORDS + 40 * i + 8, "<B") for i in (4, 14, 15)) == (46, 4, 32)
    else:
        assert (len(draws), after["crt"]) == (2002, 0x74F33252)
        assert before["tiles"] == after["tiles"]
    assert before["caches"] == after["caches"]
    assert explored(after, viewer) == 60
    assert bytes(cpu.mem_read(city_region[0], len(cities))) == cities
    arrivals = []
    for slot, (old, new) in enumerate(zip(
            struct.iter_unpack("<40s", units), struct.iter_unpack("<40s", native_units), strict=True)):
        old_id = struct.unpack_from("<I", old[0], 30)[0]
        record = new[0]
        native_id = struct.unpack_from("<I", record, 30)[0]
        if old_id == 0 and native_id != 0:
            arrivals.append({
                "slot": slot, "native_id": native_id,
                "position": list(struct.unpack_from("<hh", record)),
                "type": record[8], "owner": record[9], "visibility": record[11],
                "orders": record[17], "veteran": bool(record[7] & 32),
                "links": list(struct.unpack_from("<hh", record, 26)),
            })
    if restore_table:
        assert [(a["slot"], a["position"], a["visibility"]) for a in arrivals] == [
            (4, [60, 6], 16), (14, [60, 6], 17), (15, [60, 6], 17),
        ]
    else:
        assert not arrivals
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
        "arrivals": arrivals,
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


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn55-civ7-second-south.json").read_text())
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
        root, "human::staged_round::tests::installed_turn55_civ7_second_south_keeps_saved_observation",
        "TOTENGINE_TURN56_ANNUAL_EVIDENCE",
    )
    report = {"schema": 1, **{key: prior[key] for key in ("binary_sha256", "source", "rules", "city_names")}}
    for label, restore_table in [("prepared_control", False), ("captured_table", True)]:
        prepared, report[label] = prepare_round(
            home, binary, prior["source"]["path"], rules,
            lambda original, viewer, city: measure_annual(
                original, viewer, city, rules, names, state, landmass_table, restore_table=restore_table),
        )
        assert prepared["annual_update"] == annual["annual_update"]
    report["scope"] = __doc__.strip()
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
