#!/usr/bin/env python3
"""Measure the prepared Original civ-7 eastward transfer on turn 62.

The schema-105 replay supplies the state just before the order for
slot 44. Native scheduling and the preceding engine-policy orders are outside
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
        original, viewer, city_region, rules, names, state, active_civ=7, turn=62)
    _, _, units, cities = installed
    joined = measure_step(original, viewer, city_region, 1, installed, mover=44)
    assert joined["return"] == 1 and joined["viewer_tiles"] == [60, 60]
    assert joined["unit_changes"] == [
        [7, 28, 44, 255], [7, 29, 0, 255], [33, 26, 255, 44], [33, 27, 255, 0],
        [44, 0, 13, 15], [44, 10, 0, 6], [44, 26, 7, 255], [44, 27, 0, 255],
        [44, 28, 255, 33], [44, 29, 255, 0],
    ]
    assert joined["crt_before"] == joined["crt_after"] == 0x7FFC9D63
    assert joined["observation_calls"] == [[44, 1]]
    for field in ("tile_changes", "cache_changes", "civ_record_changes", "city_changes",
                  "crt_draws"):
        assert not joined[field]
    return {
        "engine_boundary": boundary_hashes(state, units, cities),
        "eastward_order": joined,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn62-civ7-followon.json").read_text())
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
        root, "human::staged_round::tests::installed_turn62_civ7_followon_keeps_saved_observation",
        "TOTENGINE_TURN62_CIV7_EAST_EVIDENCE",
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
