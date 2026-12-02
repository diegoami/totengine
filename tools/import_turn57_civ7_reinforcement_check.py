#!/usr/bin/env python3
"""Measure the turn-57 approach and exhausted southward order for slot 44.

Prepare the Original from the schema-72 replay just before the city
departure. Execute both supplied movement callbacks on the same state so
the first move's three spent thirds carry into the southward attempt.
The engine supplies the preceding opponent orders.
"""
import argparse
import json
import os
from pathlib import Path
from unicorn import UC_HOOK_CODE
from import_event_tail_check import digest
from import_opponent_combat_view_check import CRT, run_attack
from import_phase_check import CIV, STRIDE, read
from import_round_close_check import prepare_round
from import_turn50_civ5_pair_check import engine_boundary
from import_turn51_civ7_stack_check import boundary_hashes, install_civ7_boundary
from import_turn52_round_close_check import unit_changes
from import_turn_start_refresh_check import DRAW, capture, differences
from import_unit_setup_check import UNIT_RECORDS
from totctl import parse_rules

def measure_step(original, viewer, city_region, direction, installed, *, mover=44):
    area, caches, _units, cities = installed
    units = bytes(original.cpu.mem_read(UNIT_RECORDS, len(_units)))
    cpu = original.cpu
    before = capture(original, caches, area)
    civ_before = bytes(cpu.mem_read(CIV, 8 * STRIDE))
    draws = []
    hook = cpu.hook_add(UC_HOOK_CODE, lambda *_: draws.append(read(original, CRT, "<I")),
                        begin=DRAW, end=DRAW)
    try:
        result, hosts, display, observed = run_attack(original, (mover, direction, 3), memory_rects=True)
    finally:
        cpu.hook_del(hook)
    after = capture(original, caches, area)
    changes = unit_changes(units, bytes(cpu.mem_read(UNIT_RECORDS, len(units))))
    return {
        "mover": mover, "direction": direction,
        "return": result, "unit_changes": changes,
        "tile_changes": differences(before["tiles"], after["tiles"]),
        "cache_changes": [[seat, *change] for seat, (old, new) in enumerate(
                zip(before["caches"], after["caches"], strict=True), 1)
            for change in differences(old, new)],
        "civ_record_changes": [[offset // STRIDE, offset % STRIDE, old, new]
                for offset, old, new in differences(civ_before, bytes(cpu.mem_read(CIV, 8 * STRIDE)))],
        "city_changes": differences(cities, bytes(cpu.mem_read(city_region[0], len(cities)))),
        "viewer_tiles": [sum(bool(mask & (1 << viewer)) for mask in view["tiles"][4::6])
                             for view in (before, after)],
        "crt_before": before["crt"], "crt_after": after["crt"], "crt_draws": draws,
        "observation_calls": observed, "host_substitutes": hosts, "display_substitutes": display,
    }



def measure(original, viewer, city_region, rules, names, state):
    installed = install_civ7_boundary(
        original, viewer, city_region, rules, names, state, active_civ=7, turn=57)
    _, _, units, cities = installed
    approach = measure_step(original, viewer, city_region, 2, installed)
    exhausted = measure_step(original, viewer, city_region, 3, installed)
    for result in (approach, exhausted):
        assert result["return"] == 1 and result["viewer_tiles"] == [60, 60]
        assert not result["civ_record_changes"] and not result["city_changes"]
        assert result["crt_before"] == 0x792C6113
    assert approach["unit_changes"] == [
        [29, 26, 44, 255], [29, 27, 0, 255], [44, 0, 8, 9], [44, 2, 46, 47],
        [44, 6, 0, 64], [44, 10, 0, 3], [44, 13, 0, 2], [44, 28, 29, 255], [44, 29, 0, 255],
    ]
    assert approach["tile_changes"] == [[11305, 0, 1]]
    assert approach["cache_changes"] == [[7, 1884, 0, 1]]
    assert approach["crt_after"] == 0x792C6113 and not approach["crt_draws"]
    assert approach["observation_calls"] == [[44, 1]]
    assert exhausted["unit_changes"] == [[44, 10, 3, 6]]
    assert not exhausted["tile_changes"] and not exhausted["cache_changes"]
    assert exhausted["crt_after"] == 0x81A3878A and exhausted["crt_draws"] == [0x792C6113]
    assert not exhausted["observation_calls"]
    return {
        "engine_boundary": boundary_hashes(state, units, cities),
        "approach": approach, "southward_order": exhausted,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn57-civ7-founding.json").read_text())
    annual = json.loads((evidence / "import-round-close.json").read_text())
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    assert digest(binary) == prior["binary_sha256"] == annual["binary_sha256"]
    for role in ("source", "rules", "city_names"):
        item = prior[role]
        assert digest((home / item["path"]).read_bytes()) == item["sha256"]
    rules = parse_rules(home / prior["rules"]["path"])
    names = (home / prior["city_names"]["path"]).read_bytes().splitlines()
    state = engine_boundary(
        root, "human::staged_round::tests::installed_turn57_civ7_founding_keeps_saved_observation",
        "TOTENGINE_TURN57_REINFORCEMENT_APPROACH_EVIDENCE",
    )
    prepared, result = prepare_round(
        home, binary, prior["source"]["path"], rules,
        lambda original, viewer, city: measure(original, viewer, city, rules, names, state),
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
