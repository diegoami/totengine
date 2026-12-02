#!/usr/bin/env python3
"""Measure the prepared turn-54 annual callback and first civ-2 city entry.

The engine supplies the schema-52 and 53 annual boundaries and the
schema-53 projection immediately before civ 2 orders slot 27 east.
Native turn scheduling, policy selection and live input are outside
the prepared callbacks.
"""
import argparse
import json
import os
from pathlib import Path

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
from totctl import parse_rules


def explored(data, viewer):
    return sum(bool(mask & (1 << viewer)) for mask in data["tiles"][4::6])


def measure_annual(original, viewer, city_region, rules, names, baseline, staged):
    state = baseline["before"]
    assert state == staged["before"]
    area, caches, units, cities = install_civ7_boundary(
        original, viewer, city_region, rules, names, state, active_civ=8, turn=53)
    cpu = original.cpu
    original.write(0x607655, viewer, "<B")
    before = capture(original, caches, area)
    writes, draws, stopped, completed = run_hooked(
        original, cpu, ENTRY, 0xffffffff, area, viewer, stop_on_tiles=False)
    after = capture(original, caches, area)
    native_units = bytes(cpu.mem_read(UNIT_RECORDS, len(units)))
    changes = unit_changes(units, native_units)
    assert completed and not stopped and read(original, 0x607648, "<h") == 54
    assert len(writes) == 132 and changes == [
        [slot, 10, spent, 0]
        for slot, spent in [(6, 3), (7, 6), (9, 3), (18, 3), (26, 3), (33, 3), (36, 3), (42, 6)]]
    assert records(baseline["after"], "units") == units
    assert records(staged["after"], "units") == native_units
    assert before["tiles"] == after["tiles"]
    assert before["caches"] == after["caches"]
    assert bytes(cpu.mem_read(city_region[0], len(cities))) == cities
    assert draws == [0xF17F7555] and after["crt"] == 0x66D1D2C4
    assert baseline["annual_only_crt"] == staged["annual_only_crt"] == after["crt"]
    for replay in (baseline, staged):
        engine = replay["after"]
        assert (engine["turn"], engine["active"]) == (54, 1)
        assert before["tiles"] == bytes(engine["tiles"])
        assert b"".join(before["caches"]) == bytes(engine["memory"])
        assert records(engine, "cities") == cities
        assert engine["crt"] == 0xFFF93677
        assert engine["crt_draws"] - state["crt_draws"] == 2
    assert explored(after, viewer) == 60
    return {
        "engine_boundary": boundary_identity(state), "unit_changes": changes,
        "unit_writes": len(writes), "viewer_tiles": 60,
        "native_crt_draws": draws, "native_crt_after": after["crt"],
        "engine_without_events_crt": staged["annual_only_crt"],
        "engine_with_events_crt": staged["after"]["crt"], "engine_with_events_draws": 2,
    }


def measure_civ2(original, viewer, city_region, rules, names, state):
    area, caches, units, cities = install_civ7_boundary(
        original, viewer, city_region, rules, names, state, active_civ=2, turn=54)
    cpu = original.cpu
    before = capture(original, caches, area)
    civ_before = bytes(cpu.mem_read(CIV, 8 * STRIDE))
    result, hosts, display, observed = run_attack(original, (27, 1, 3), memory_rects=True)
    after = capture(original, caches, area)
    changes = unit_changes(units, bytes(cpu.mem_read(UNIT_RECORDS, len(units))))
    assert result == 1 and observed == [[27, 1]]
    assert changes == [[27, 0, 64, 66], [27, 6, 0, 64], [27, 7, 1, 0],
                       [27, 10, 0, 3], [27, 13, 255, 1]]
    tile_changes = differences(before["tiles"], after["tiles"])
    cache_changes = [[seat, *change] for seat, (old, new) in enumerate(
        zip(before["caches"], after["caches"], strict=True), 1)
        for change in differences(old, new)]
    assert tile_changes == [[8833, 1, 0], [8839, 2, 3]]
    assert cache_changes == [[2, 1472, 1, 0], [2, 1473, 2, 3]]
    assert before["crt"] == after["crt"] == 0xFFF93677
    assert explored(after, viewer) == 60
    assert bytes(cpu.mem_read(city_region[0], len(cities))) == cities
    assert bytes(cpu.mem_read(CIV, 8 * STRIDE)) == civ_before
    return {
        "engine_boundary": boundary_identity(state), "unit_changes": changes,
        "tile_changes": tile_changes, "cache_changes": cache_changes,
        "observation_calls": observed, "crt": after["crt"], "viewer_tiles": 60,
        "host_substitutes": hosts, "display_substitutes": display,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn53-civ7-west.json").read_text())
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
    export = "TOTENGINE_TURN54_ANNUAL_EVIDENCE"
    baseline = engine_boundary(root, tests + "turn53_civ7_west_exhaustion_keeps_saved_observation", export)
    staged = engine_boundary(root, tests + "turn54_annual_refresh_keeps_saved_observation", export)
    report = {"schema": 1, **{key: prior[key] for key in ("binary_sha256", "source", "rules", "city_names")}}
    for key, measure in [
        ("annual", lambda original, viewer, city: measure_annual(
            original, viewer, city, rules, names, baseline, staged)),
        ("civ2_entry", lambda original, viewer, city: measure_civ2(
            original, viewer, city, rules, names, staged["civ2_before"])),
    ]:
        prepared, report[key] = prepare_round(home, binary, prior["source"]["path"], rules, measure)
        assert prepared["annual_update"] == annual["annual_update"]
    report["scope"] = __doc__.strip()
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
