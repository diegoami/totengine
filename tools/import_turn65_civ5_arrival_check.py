#!/usr/bin/env python3
"""Measure slot 30’s approach and successful northeastward join on turn 65.

The schema-117 replay supplies the state just before the two supplied
moves. Execute them consecutively so the approach's three spent thirds
carry into the northeastward join. Native scheduling stays outside the probe.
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
        original, viewer, city_region, rules, names, state, active_civ=5, turn=65)
    _, _, units, cities = installed
    approach = measure_step(original, viewer, city_region, 0, installed, mover=30)
    joined = measure_step(original, viewer, city_region, 0, installed, mover=30)
    for result in (approach, joined):
        assert result["return"] == 1 and result["viewer_tiles"] == [60, 60]
        assert not result["civ_record_changes"] and not result["city_changes"]
        assert result["crt_before"] == result["crt_after"] == 0x50C31F06
        assert not result["crt_draws"] and result["observation_calls"] == [[30, 1]]
    assert approach["unit_changes"] == [[30, 0, 45, 46], [30, 2, 43, 42], [30, 10, 0, 3], [30, 13, 3, 0]]
    assert approach["tile_changes"] == [[10219, 0, 1], [10453, 1, 0]]
    assert approach["cache_changes"] == [[5, 1703, 0, 1], [5, 1742, 1, 0]]
    assert joined["unit_changes"] == [
        [10, 26, 255, 30], [10, 27, 255, 0], [30, 0, 46, 47], [30, 2, 42, 41],
        [30, 10, 3, 6], [30, 28, 255, 10], [30, 29, 255, 0],
    ]
    assert joined["tile_changes"] == [[10219, 1, 0]]
    assert joined["cache_changes"] == [[5, 1703, 1, 0]]
    return {
        "engine_boundary": boundary_hashes(state, units, cities),
        "approach": approach,
        "northeastward_order": joined,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn65-opening.json").read_text())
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
        root, "human::staged_round::tests::installed_turn65_opening_keeps_saved_observation",
        "TOTENGINE_TURN65_CIV5_APPROACH_EVIDENCE",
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
