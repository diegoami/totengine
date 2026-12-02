#!/usr/bin/env python3
"""Measure the prepared Original civ-6 northward city entry on turn 63.

The schema-110 replay supplies the state just before the order for
slot 5. Native scheduling and the preceding engine-policy orders are outside
the probe.
"""
import argparse
import json
import os
from pathlib import Path

from import_event_tail_check import digest
from import_round_close_check import prepare_round
from import_turn50_civ5_pair_check import engine_boundary
from import_turn51_civ7_stack_check import boundary_hashes, install_civ7_boundary
from import_turn57_civ7_reinforcement_check import measure_step
from totctl import parse_rules


def measure(original, viewer, city_region, rules, names, state):
    installed = install_civ7_boundary(
        original, viewer, city_region, rules, names, state, active_civ=6, turn=63)
    _, _, units, cities = installed
    joined = measure_step(original, viewer, city_region, 7, installed, mover=5)
    assert joined["return"] == 1 and joined["viewer_tiles"] == [60, 60]
    assert joined["unit_changes"] == [
        [5, 2, 13, 11], [5, 6, 0, 64], [5, 7, 1, 0], [5, 10, 0, 3], [5, 13, 255, 7],
    ]
    assert joined["tile_changes"] == [[2701, 2, 3], [3181, 1, 0]]
    assert joined["cache_changes"] == [[6, 450, 2, 3], [6, 530, 1, 0]]
    assert joined["crt_before"] == joined["crt_after"] == 0x62B6C5E4
    assert joined["observation_calls"] == [[5, 1]]
    for field in ("civ_record_changes", "city_changes", "crt_draws"):
        assert not joined[field]
    return {
        "engine_boundary": boundary_hashes(state, units, cities),
        "northward_order": joined,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn63-civ5-arrival.json").read_text())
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
        root, "human::staged_round::tests::installed_turn63_civ5_arrival_keeps_saved_observation",
        "TOTENGINE_TURN63_CIV6_ENTRY_EVIDENCE",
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
