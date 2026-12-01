#!/usr/bin/env python3
"""Measure civ 6's founding from the schema-41 turn-52 saved projection.

Supply the replay state after the measured civ-5 attack and civ 6's first
move. Execute the prepared native founding callback for slot 14. The
surrounding native turn, native order selection and full AI state are
outside this probe.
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
        original, viewer, city_region, rules, names, state, active_civ=6, turn=52)
    # The earlier prepared founding left its city name token mapped.
    original.cpu.mem_unmap(0x900000, 4096)
    original.write(0x5D156C, 0, "<B")
    original.write(0x6031B8, 1, "<h")
    result = run_prepared_founding(original, viewer, city_region, rules, names, 6, 14)
    assert (result["turn"], result["founder"], result["location"]) == (52, 14, (26, 22))
    assert (result["city_slot"], result["city_owner"], result["city_size"]) == (13, 6, 1)
    assert (result["city_flags"], result["native_build"], result["native_worked"]) == (128, 0, 0)
    assert result["native_city_id"] == 3 and result["unit_extent"] == [43, 43]
    assert result["founder_deleted_coordinates"] == [-700, -700]
    assert result["founder_changes"] == [
        (0, 26, 68), (1, 0, 253), (2, 22, 68), (3, 0, 253), (4, 0, 68), (5, 0, 253), (30, 20, 0),
    ]
    assert state["city_counts"][6] == 3
    assert result["civ_record_changes"] == [(6, 22, 47, 52), (6, 112, 3, 4), (6, 224, 1, 0), (6, 384, 2, 3)]
    assert result["crt_state"] == state["crt"] == 0xD4771200 and result["explored_tiles"] == 60
    assert result["memory_changes"] == [(seat, 893, int(seat == 6), 2) for seat in range(1, 8)]
    assert result["map_changes"] == [
        (4874, 0, 192), (5108, 0, 192), (5114, 0, 192), (5120, 0, 192), (5126, 0, 192),
        (5351, 252, 244), (5354, 0, 192), (5359, 1, 2), (5360, 0, 192), (5366, 0, 192),
        (5588, 0, 192), (5594, 0, 192), (5600, 0, 192), (5606, 0, 192), (5609, 107, 99),
        (5834, 0, 192), (5840, 0, 192), (5846, 0, 192), (5849, 108, 100), (6074, 0, 192),
        (6080, 0, 192), (6563, 252, 244),
    ]
    return {"engine_boundary": boundary_hashes(state, units, cities), "founding": result}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn52-civ5-combat.json").read_text())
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
        root, "human::staged_round::tests::installed_turn52_civ5_combat_keeps_saved_observation",
        "TOTENGINE_TURN52_CIV6_FOUNDING_EVIDENCE",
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
