#!/usr/bin/env python3
"""Measure civ 7’s southward stack arrival from the schema-77 replay.

Install the prepared Original state after the preceding engine-policy
orders. Execute slot 44’s supplied move from (9,47) to (9,49).
Native scheduling remains outside this callback.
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

def measure(original, viewer, city_region, rules, names, state):
    area, caches, units, cities = install_civ7_boundary(
        original, viewer, city_region, rules, names, state, active_civ=7, turn=58)
    cpu = original.cpu
    before = capture(original, caches, area)
    civ_before = bytes(cpu.mem_read(CIV, 8 * STRIDE))
    draws = []
    hook = cpu.hook_add(UC_HOOK_CODE, lambda *_: draws.append(read(original, CRT, "<I")),
                        begin=DRAW, end=DRAW)
    try:
        result, hosts, display, observed = run_attack(original, (44, 3, 3), memory_rects=True)
    finally:
        cpu.hook_del(hook)
    after = capture(original, caches, area)
    changes = unit_changes(units, bytes(cpu.mem_read(UNIT_RECORDS, len(units))))
    assert result == 1 and observed == [[44, 1]]
    assert not draws and before["crt"] == after["crt"] == 0x57d2c7c7
    assert bytes(cpu.mem_read(CIV, 8 * STRIDE)) == civ_before
    assert bytes(cpu.mem_read(city_region[0], len(cities))) == cities
    assert all(sum(bool(mask & (1 << viewer)) for mask in view["tiles"][4::6]) == 60
               for view in (before, after))
    assert changes == [
        [33, 26, 255, 44], [33, 27, 255, 0],
        [44, 2, 47, 49], [44, 10, 0, 6], [44, 13, 2, 3],
        [44, 28, 255, 33], [44, 29, 255, 0],
    ]
    assert differences(before["tiles"], after["tiles"]) == [[11305, 1, 0]]
    assert differences(before["caches"][6], after["caches"][6]) == [[1884, 1, 0]]
    assert all(old == new for seat, (old, new) in enumerate(
        zip(before["caches"], after["caches"], strict=True), 1) if seat != 7)
    return {
        "engine_boundary": boundary_hashes(state, units, cities),
        "callback": {
            "mover": 44, "resident": 33, "direction": 3,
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
        },
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn58-civ5-city-entry.json").read_text())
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
        root, "human::staged_round::tests::installed_turn58_civ5_city_entry_keeps_saved_observation",
        "TOTENGINE_TURN58_CIV7_ARRIVAL_EVIDENCE",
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
