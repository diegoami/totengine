#!/usr/bin/env python3
"""Measure the founding at (22,48) from the schema-71 all-Skip replay.

The engine supplies the position after the westward transfer and the
following moves. Execute the prepared Original founding callback with
slot 40. Native scheduling and the choice of order are outside the probe.
"""
import argparse
import json
import os
from pathlib import Path
from import_event_tail_check import digest
from import_opponent_founding_check import run_prepared_founding
from import_round_close_check import prepare_round
from import_turn50_civ5_pair_check import engine_boundary
from import_turn51_civ7_stack_check import boundary_hashes, install_civ7_boundary
from totctl import parse_rules

def measure(original, viewer, city_region, rules, names, state):
    _, _, units, cities = install_civ7_boundary(
        original, viewer, city_region, rules, names, state, active_civ=7, turn=57)
    original.cpu.mem_unmap(0x900000, 4096)
    original.write(0x5D156C, 0, "<B")
    original.write(0x6031B8, 1, "<h")
    result = run_prepared_founding(original, viewer, city_region, rules, names, 7, 40)
    assert (result["turn"], result["founder"], result["location"]) == (57, 40, (22, 48))
    assert (result["city_slot"], result["city_owner"], result["city_size"]) == (16, 7, 1)
    assert (result["city_flags"], result["native_build"], result["native_worked"]) == (2176, 0, 0)
    assert result["native_city_id"] == 3 and result["unit_extent"] == [45, 45]
    assert result["founder_deleted_coordinates"] == [-800, -800]
    assert result["crt_state"] == state["crt"] == 0x792C6113 and result["explored_tiles"] == 60
    assert result["memory_changes"] == [(seat, 1931, int(seat == 7), 2) for seat in range(1, 8)]
    assert state["city_counts"][7] == 3
    assert result["founder_changes"] == [
        (0, 22, 224), (1, 0, 252), (2, 48, 224), (3, 0, 252),
        (4, 0, 224), (5, 0, 252), (30, 58, 0),
    ]
    assert result["civ_record_changes"] == [
        (7, 22, 28, 57), (7, 112, 3, 4), (7, 224, 1, 0), (7, 384, 2, 3),
    ]
    assert result["map_changes"] == [
        (10391, 92, 84), (10862, 0, 224), (10868, 0, 224), (11102, 0, 224),
        (11108, 0, 224), (11111, 125, 117), (11114, 0, 224), (11342, 0, 224),
        (11348, 0, 224), (11354, 0, 224), (11582, 0, 224), (11587, 1, 2),
        (11588, 0, 224), (11591, 121, 113), (11594, 0, 224), (11816, 0, 224),
        (11822, 0, 224), (11828, 0, 224), (11834, 0, 224),
    ]
    return {"engine_boundary": boundary_hashes(state, units, cities), "founding": result}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn57-civ7-west.json").read_text())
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
        root, "human::staged_round::tests::installed_turn57_civ7_west_keeps_saved_observation",
        "TOTENGINE_TURN57_CIV7_FOUNDING_EVIDENCE",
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
