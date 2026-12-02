#!/usr/bin/env python3
"""Measure slot 30’s approach and exhausted westward order on turn 59.

Prepare the Original from the schema-81 all-Skip replay. Execute both
supplied movement callbacks on the same state so the first move’s
three spent thirds carry into the westward attempt.
The engine supplies the preceding opponent orders.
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
        original, viewer, city_region, rules, names, state, active_civ=5, turn=59)
    _, _, units, cities = installed
    approach = measure_step(original, viewer, city_region, 3, installed, mover=30)
    exhausted = measure_step(original, viewer, city_region, 5, installed, mover=30)
    for result in (approach, exhausted):
        assert result["return"] == 1 and result["viewer_tiles"] == [60, 60]
        assert not result["civ_record_changes"] and not result["city_changes"]
        assert result["crt_before"] == 0xDC9D6C79
    assert approach["unit_changes"] == [[30, 2, 47, 49], [30, 10, 0, 3], [30, 13, 2, 3]]
    assert approach["tile_changes"] == [[11389, 1, 0], [11869, 0, 1]]
    assert approach["cache_changes"] == [[5, 1898, 1, 0], [5, 1978, 0, 1]]
    assert approach["crt_after"] == 0xDC9D6C79 and not approach["crt_draws"]
    assert approach["observation_calls"] == [[30, 1]]
    assert exhausted["unit_changes"] == [[30, 10, 3, 6]]
    assert not exhausted["tile_changes"] and not exhausted["cache_changes"]
    assert exhausted["crt_after"] == 0x80897D58 and exhausted["crt_draws"] == [0xDC9D6C79]
    assert not exhausted["observation_calls"]
    return {
        "engine_boundary": boundary_hashes(state, units, cities),
        "approach": approach, "westward_order": exhausted,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn59-opening.json").read_text())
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
        root, "human::staged_round::tests::installed_turn59_opening_keeps_saved_observation",
        "TOTENGINE_TURN59_CIV5_APPROACH_EVIDENCE",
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
