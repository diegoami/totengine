#!/usr/bin/env python3
"""Compare the turn-51 annual update with the schema-34 engine handoff.

Supply the engine's full surface, seven memories, units, cities, civ
counts, technologies, treaty rows and CRT after the opponent action cap.
Execute the prepared native annual callback with the human owner restored
by the outer-loop convention. Compare the engine's round with and without
event evaluation. The native turn-start event scheduler is outside this probe.
"""
import argparse
import json
import os
from pathlib import Path

from unicorn import UC_HOOK_CODE
from unicorn.x86_const import UC_X86_REG_EBP

from import_event_tail_check import digest
from import_phase_check import read
from import_round_close_check import ENTRY, prepare_round
from import_turn50_civ5_pair_check import engine_boundary
from import_turn51_civ7_stack_check import boundary_hashes, install_civ7_boundary
from import_turn_start_refresh_check import DRAW, capture, differences, run_hooked
from import_unit_setup_check import UNIT_RECORDS
from totctl import parse_rules


def unit_changes(before, after):
    return [[offset // 40, offset % 40, old, new]
            for offset, old, new in differences(before, after)]


def measure(original, viewer, city_region, rules, names, boundary):
    state, engine = boundary["before"], boundary["after"]
    assert (state["turn"], state["active"], engine["turn"], engine["active"]) == (51, 8, 52, 1)
    area, caches, units, cities = install_civ7_boundary(
        original, viewer, city_region, rules, names, state, active_civ=8)
    cpu = original.cpu
    original.write(0x607655, viewer, "<B")
    before = capture(original, caches, area)
    callers, counts, chosen = [], [], []

    def trace(_, pc, *_args):
        if pc == DRAW:
            callers.append(read(original, cpu.reg_read(original.sp), "<I"))
        else:
            frame = cpu.reg_read(UC_X86_REG_EBP)
            if pc == 0x46EC16:
                counts.append(read(original, frame - 12, "<i"))
            else:
                chosen.append(read(original, frame - 48, "<i"))

    hooks = [cpu.hook_add(UC_HOOK_CODE, trace, begin=pc, end=pc)
             for pc in (DRAW, 0x46EC16, 0x46EC88)]
    try:
        writes, draws, stopped, completed = run_hooked(
            original, cpu, ENTRY, 0xffffffff, area, viewer, stop_on_tiles=False)
    finally:
        for hook in hooks:
            cpu.hook_del(hook)
    after = capture(original, caches, area)
    native_units = bytes(cpu.mem_read(UNIT_RECORDS, len(units)))
    engine_units = b"".join(map(bytes, engine["units"]))
    raw_changes = unit_changes(units, native_units)
    expected = [
        [slot, offset, raw[offset], 0]
        for slot, raw in enumerate(state["units"])
        if 0 < int.from_bytes(bytes(raw[30:34]), "little") < 0x80000000
        for offset in (10, 16) if raw[offset]
    ]
    assert completed and not stopped and read(original, 0x607648, "<h") == 52
    assert raw_changes == expected and len(raw_changes) == 13
    assert len(writes) == 140 and {offset for _, offset, _, _ in raw_changes} == {10, 16}
    assert units == engine_units
    assert before["tiles"] == after["tiles"] == bytes(engine["tiles"])
    assert before["caches"] == after["caches"]
    assert b"".join(after["caches"]) == bytes(engine["memory"])
    assert sum(bool(mask & (1 << viewer)) for mask in after["tiles"][4::6]) == 60
    assert bytes(cpu.mem_read(city_region[0], len(cities))) == cities
    assert callers == [0x46EC27] and counts == chosen == [13]
    assert draws == [0x075B2BB5] and after["crt"] == 0xA4D02FA4
    assert boundary["annual_only_crt"] == after["crt"]
    assert boundary["annual_only_draws"] == state["crt_draws"] + 1
    assert boundary["with_events_crt"] == engine["crt"] == 0xED499FD7
    assert boundary["with_events_draws"] == engine["crt_draws"] == state["crt_draws"] + 2
    return {
        "engine_boundary": boundary_hashes(state, units, cities),
        "native_annual": {
            "entry": f"{ENTRY:08x}", "turn_after": 52, "unit_changes": raw_changes,
            "unit_write_count": len(writes), "surface_memories_and_city_records_unchanged": True,
            "viewer_explored_tiles": 60, "crt_before": before["crt"], "crt_after": after["crt"],
            "crt_draws": draws, "crt_return_addresses": [f"{pc:08x}" for pc in callers],
            "barbarian_surface_city_count": counts[0], "barbarian_selected_slot": chosen[0],
        },
        "schema_34_round": {
            "unit_changes": [], "annual_only_crt": boundary["annual_only_crt"],
            "annual_only_draws": boundary["annual_only_draws"] - state["crt_draws"],
            "with_events_crt": engine["crt"],
            "with_events_draws": boundary["with_events_draws"] - state["crt_draws"],
            "viewer_explored_tiles": 60,
        },
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn51-civ7-retries.json").read_text())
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
        root, "human::staged_round::tests::installed_turn51_civ7_retries_reach_human_turn52",
        "TOTENGINE_TURN52_ROUND_CLOSE_EVIDENCE",
    )
    prepared, result = prepare_round(
        home, binary, prior["source"]["path"], rules,
        lambda original, viewer, city: measure(original, viewer, city, rules, names, boundary),
    )
    assert prepared["annual_update"] == annual["annual_update"]
    report = {
        "schema": 1, **{key: prior[key] for key in ("binary_sha256", "source", "rules", "city_names")},
        **result, "scope": __doc__.strip(),
    }
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
