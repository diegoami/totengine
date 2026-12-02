#!/usr/bin/env python3
"""Measure the founding at (62,36) from the schema-79 replay.

The engine supplies the position after the annual refresh and the first
four civ-2 moves. Execute the prepared Original founding callback with
slot 39. Native scheduling and the choice of order are outside the probe.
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
        original, viewer, city_region, rules, names, state, active_civ=2, turn=59)
    original.cpu.mem_unmap(0x900000, 4096)
    original.write(0x5D156C, 0, "<B")
    original.write(0x6031B8, 1, "<h")
    result = run_prepared_founding(original, viewer, city_region, rules, names, 2, 39)
    assert state["units"][39][10] == 0
    assert (result["turn"], result["founder"], result["location"]) == (59, 39, (62, 36))
    assert (result["city_slot"], result["city_owner"], result["city_size"]) == (17, 2, 1)
    assert (result["city_flags"], result["native_build"], result["native_worked"]) == (2176, 0, 0)
    assert result["native_city_id"] == 3 and result["unit_extent"] == [45, 45]
    assert result["founder_deleted_coordinates"] == [-300, -300]
    assert result["crt_state"] == state["crt"] == 0xDC9D6C79 and result["explored_tiles"] == 60
    assert result["memory_changes"] == [(seat, 1471, int(seat == 2), 2) for seat in range(1, 8)]
    assert state["city_counts"][2] == 4
    assert result["founder_changes"] == [
        (0, 62, 212), (1, 0, 254), (2, 36, 212), (3, 0, 254),
        (4, 0, 212), (5, 0, 254), (30, 67, 0),
    ]
    assert result["civ_record_changes"] == [
        (2, 22, 31, 59), (2, 112, 4, 5), (2, 224, 1, 0), (2, 384, 1, 2),
    ]
    assert result["map_changes"] == [
        (8582, 0, 64), (8822, 0, 64), (8827, 1, 2), (8828, 0, 64),
        (9056, 0, 64), (9062, 0, 64), (9302, 0, 64), (9308, 0, 64), (9548, 0, 64),
    ]
    return {"engine_boundary": boundary_hashes(state, units, cities), "founding": result}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn59-annual.json").read_text())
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
        root, "human::staged_round::tests::installed_turn59_annual_refresh_keeps_saved_observation",
        "TOTENGINE_TURN59_CIV2_FOUNDING_EVIDENCE",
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
