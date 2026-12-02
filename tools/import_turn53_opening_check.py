#!/usr/bin/env python3
"""Measure the prepared annual refresh and opening selector into turn 53.

The annual callback uses the schema-43 replay after civ 7's End Turn. The
selector uses the schema-44 projection after the engine's turn-53 civ 2
pass. Native turn scheduling, event evaluation and live input are outside
these callbacks.
"""
import argparse
import json
import os
from collections import Counter
from pathlib import Path

from import_event_tail_check import digest
from import_phase_check import read
from import_round_close_check import ENTRY, prepare_round
from import_turn50_civ5_pair_check import engine_boundary
from import_turn51_civ7_stack_check import boundary_hashes, install_civ7_boundary
from import_turn52_round_close_check import unit_changes
from import_turn_start_refresh_check import capture, run_hooked
from import_unit_setup_check import ACTIVE_SLOT, UNIT_RECORDS
from totctl import parse_rules


def records(state, key):
    return b"".join(map(bytes, state[key]))


def boundary_identity(state):
    return boundary_hashes(state, records(state, "units"), records(state, "cities"))


def measure_annual(original, viewer, city_region, rules, names, baseline, staged):
    state = baseline["before"]
    assert state == staged["before"]
    area, caches, units, cities = install_civ7_boundary(
        original, viewer, city_region, rules, names, state, active_civ=8, turn=52)
    cpu = original.cpu
    original.write(0x607655, viewer, "<B")
    before = capture(original, caches, area)
    writes, draws, stopped, completed = run_hooked(
        original, cpu, ENTRY, 0xffffffff, area, viewer, stop_on_tiles=False)
    after = capture(original, caches, area)
    native_units = bytes(cpu.mem_read(UNIT_RECORDS, len(units)))
    changes = unit_changes(units, native_units)
    assert completed and not stopped and read(original, 0x607648, "<h") == 53
    assert len(writes) == 132
    assert changes == [[slot, 10, spent, 0] for slot, spent in
                       [(6, 3), (9, 3), (18, 3), (26, 3), (30, 3),
                        (33, 6), (36, 3), (41, 9), (42, 6)]]
    assert records(baseline["after"], "units") == units
    assert records(staged["after"], "units") == native_units
    assert before["tiles"] == after["tiles"]
    assert before["caches"] == after["caches"]
    assert bytes(cpu.mem_read(city_region[0], len(cities))) == cities
    assert draws == [0xD4771200] and after["crt"] == 0x598968C3
    assert baseline["annual_only_crt"] == staged["annual_only_crt"] == after["crt"]
    assert baseline["annual_only_draws"] == staged["annual_only_draws"] == 1
    for replay in (baseline, staged):
        engine = replay["after"]
        assert (engine["turn"], engine["active"]) == (53, 1)
        assert before["tiles"] == bytes(engine["tiles"])
        assert b"".join(before["caches"]) == bytes(engine["memory"])
        assert records(engine, "cities") == cities
        assert engine["crt"] == 0xADA7307A
        assert engine["crt_draws"] - state["crt_draws"] == 2
    explored = sum(bool(mask & (1 << viewer)) for mask in after["tiles"][4::6])
    assert explored == 60
    return {
        "engine_boundary": boundary_identity(state),
        "native_annual": {
            "entry": f"{ENTRY:08x}", "turn_after": 53, "unit_changes": changes,
            "unit_write_count": len(writes), "viewer_explored_tiles": explored,
            "surface_memories_and_city_records_unchanged": True,
            "crt_before": before["crt"], "crt_draws": draws, "crt_after": after["crt"],
        },
        "engine_annual": {
            "schema_43_unit_changes": [],
            "schema_44_unit_changes": changes,
            "without_events_crt": after["crt"], "without_events_draws": 1,
            "with_events_crt": staged["after"]["crt"], "with_events_draws": 2,
        },
    }


def measure_focus(original, viewer, city_region, rules, names, state, *, turn=53):
    area, caches, units, cities = install_civ7_boundary(
        original, viewer, city_region, rules, names, state, active_civ=4, turn=turn)
    original.write(ACTIVE_SLOT, -1, "<h")
    before = capture(original, caches, area)

    def select(x, y):
        original.write(0x5F46FC, x, "<h")
        original.write(0x5F46F8, y, "<h")
        return original.call(0x56CB3D, 0xffffffff, 1)

    width, height = (read(original, at, "<h") for at in (0x6705A0, 0x6705A2))
    hits = Counter()
    raster = 0xcbf29ce484222325
    for y in range(height):
        for x in range(y % 2, width, 2):
            slot = select(x, y)
            hits[slot] += 1
            raster = ((raster ^ slot) * 0x100000001b3) & 0xffffffffffffffff
    anchors = [[x, y, select(x, y)] for x, y in ((52, 8), (53, 9), (61, 5), (50, 8), (63, 5))]
    assert anchors == [[52, 8, 26], [53, 9, 26], [61, 5, 9], [50, 8, 18], [63, 5, 6]]
    assert (width, height, raster) == (80, 50, 0xe25712065c3cbbaa)
    assert hits == {6: 880, 9: 49, 18: 962, 26: 109}
    assert before == capture(original, caches, area)
    assert bytes(original.cpu.mem_read(UNIT_RECORDS, len(units))) == units
    assert bytes(original.cpu.mem_read(city_region[0], len(cities))) == cities
    return {
        "engine_boundary": boundary_identity(state), "entry": "0056cb3d",
        "width": width, "height": height, "anchors": anchors,
        "raster_fnv64": f"{raster:016x}", "slot_counts": dict(sorted(hits.items())),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn52-civ7-arrival.json").read_text())
    annual = json.loads((evidence / "import-round-close.json").read_text())
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    assert digest(binary) == prior["binary_sha256"] == annual["binary_sha256"]
    for role in ("source", "rules", "city_names"):
        item = prior[role]
        assert digest((home / item["path"]).read_bytes()) == item["sha256"]
    rules = parse_rules(home / prior["rules"]["path"])
    names = (home / prior["city_names"]["path"]).read_bytes().splitlines()
    tests = "human::staged_round::tests::installed_"
    baseline = engine_boundary(root, tests + "turn52_civ7_arrival_keeps_saved_observation",
                               "TOTENGINE_TURN53_SCHEMA43_EVIDENCE")
    staged = engine_boundary(root, tests + "turn53_annual_refresh_and_opening_focus",
                             "TOTENGINE_TURN53_OPENING_EVIDENCE")
    report = {"schema": 1, **{key: prior[key] for key in ("binary_sha256", "source", "rules", "city_names")}}
    for key, measure in [
        ("annual", lambda original, viewer, city: measure_annual(
            original, viewer, city, rules, names, baseline, staged)),
        ("focus", lambda original, viewer, city: measure_focus(
            original, viewer, city, rules, names, staged["human"])),
    ]:
        prepared, report[key] = prepare_round(home, binary, prior["source"]["path"], rules, measure)
        assert prepared["annual_update"] == annual["annual_update"]
    report["scope"] = __doc__.strip()
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
