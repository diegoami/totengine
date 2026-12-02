#!/usr/bin/env python3
"""Measure the transition from turn 63 to turn 64 on the checked replay.

The schema-112 all-Skip continuation supplies the boundary before the
annual update. Prepare the Original callback with that state and the
landmass table from the pinned save.
"""
import argparse
import json
import os
from pathlib import Path

from import_event_tail_check import digest
from import_round_close_check import prepare_round
from import_turn50_civ5_pair_check import engine_boundary
from import_turn57_annual_check import capture_annual
from totctl import parse_rules, walk_save_bytes


def measure_annual(original, viewer, city_region, rules, names, state, landmass_table):
    assert state["turn"] == 63
    result = capture_annual(original, viewer, city_region, rules, names, state, landmass_table)
    assert result["unit_extent"] == [45, 47]
    assert (result["native_crt_draw_count"], result["native_crt_after"]) == (4, 0x6D69450B)
    assert result["native_crt_return_addresses"] == {
        "0046e801": 1, "0046e831": 1, "0046eb7b": 1, "0046ec27": 1,
    }
    assert result["city_records_unchanged"] and not result["cache_changes"]
    assert result["viewer_explored_tiles"] == 60
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn63-civ6-founding.json").read_text())
    annual = json.loads((evidence / "import-round-close.json").read_text())
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    assert digest(binary) == prior["binary_sha256"] == annual["binary_sha256"]
    for role in ("source", "rules", "city_names"):
        item = prior[role]
        assert digest((home / item["path"]).read_bytes()) == item["sha256"]
    rules = parse_rules(home / prior["rules"]["path"])
    names = (home / prior["city_names"]["path"]).read_bytes().splitlines()
    saved_bytes = (home / prior["source"]["path"]).read_bytes()
    region = walk_save_bytes(saved_bytes)["sections_derived"]["blob_10240"]
    offset, size = region["offset"], region["size"]
    landmass_table = saved_bytes[offset:offset+size]
    assert len(landmass_table) == 10240
    boundary = engine_boundary(
        root, "human::staged_round::tests::installed_turn63_civ6_founding_keeps_saved_observation",
        "TOTENGINE_TURN64_ANNUAL_EVIDENCE",
    )
    state = boundary["before"]
    prepared, measurement = prepare_round(
        home, binary, prior["source"]["path"], rules,
        lambda original, viewer, city: measure_annual(original, viewer, city, rules, names, state, landmass_table))
    assert prepared["annual_update"] == annual["annual_update"]
    report = {"schema": 1, **{key: prior[key] for key in ("binary_sha256", "source", "rules", "city_names")}, **measurement, "engine": boundary["engine"], "scope": __doc__.strip()}
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
