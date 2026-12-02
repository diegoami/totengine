#!/usr/bin/env python3
"""Measure the founding at (21,11) from the schema-82 replay.

The engine supplies the position after the preceding civ-5 orders and
the civ-6 city pass. Execute the prepared Original founding callback with
slot 3. Native scheduling and the choice of order are outside the probe.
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
        original, viewer, city_region, rules, names, state, active_civ=6, turn=59)
    original.cpu.mem_unmap(0x900000, 4096)
    original.write(0x5D156C, 0, "<B")
    original.write(0x6031B8, 1, "<h")
    result = run_prepared_founding(original, viewer, city_region, rules, names, 6, 3)
    assert state["units"][3][10] == 0
    assert (result["turn"], result["founder"], result["location"]) == (59, 3, (21, 11))
    assert (result["city_slot"], result["city_owner"], result["city_size"]) == (18, 6, 1)
    assert (result["city_flags"], result["native_build"], result["native_worked"]) == (2176, 0, 0)
    assert result["native_city_id"] == 3 and result["unit_extent"] == [45, 45]
    assert result["founder_deleted_coordinates"] == [-700, -700]
    assert result["crt_state"] == state["crt"] == 0x80897D58 and result["explored_tiles"] == 60
    assert result["memory_changes"] == [(seat, 450, int(seat == 6), 2) for seat in range(1, 8)]
    assert state["city_counts"][6] == 4
    assert result["founder_changes"] == [
        (0, 21, 68), (1, 0, 253), (2, 11, 68), (3, 0, 253),
        (4, 0, 68), (5, 0, 253), (30, 62, 0),
    ]
    assert result["civ_record_changes"] == [
        (6, 22, 47, 59), (6, 112, 4, 5), (6, 224, 1, 0), (6, 384, 2, 3),
    ]
    assert result["map_changes"] == [
        (1988, 0, 192), (2228, 0, 192), (2468, 0, 192), (2474, 0, 192),
        (2701, 1, 2), (2702, 0, 192), (2708, 0, 192), (2936, 0, 192),
        (2942, 0, 192), (2948, 0, 192), (2954, 0, 192), (3176, 0, 192),
        (3182, 0, 192), (3188, 0, 192), (3422, 0, 192), (3428, 0, 192),
    ]
    return {"engine_boundary": boundary_hashes(state, units, cities), "founding": result}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn59-civ5-movement.json").read_text())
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
        root, "human::staged_round::tests::installed_turn59_civ5_movement_keeps_saved_observation",
        "TOTENGINE_TURN59_CIV6_FOUNDING_EVIDENCE",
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
