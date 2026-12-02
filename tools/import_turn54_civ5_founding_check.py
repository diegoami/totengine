#!/usr/bin/env python3
"""Measure civ 5’s founding from the schema-56 turn-54 saved projection.

Supply the replay state after the human skips all five units, ends
the turn, and the engine plays civ 5’s preceding four moves. Execute
the prepared native founding callback for slot 32.
Native turn scheduling and choice of the founding order remain outside
the prepared callback.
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
        original, viewer, city_region, rules, names, state, active_civ=5, turn=54)
    # The earlier prepared founding left its city name token mapped.
    original.cpu.mem_unmap(0x900000, 4096)
    original.write(0x5D156C, 0, "<B")
    original.write(0x6031B8, 1, "<h")
    result = run_prepared_founding(original, viewer, city_region, rules, names, 5, 32)
    assert (result["turn"], result["founder"], result["location"]) == (54, 32, (33, 47))
    assert (result["city_slot"], result["city_owner"], result["city_size"]) == (15, 5, 1)
    assert (result["city_flags"], result["native_build"], result["native_worked"]) == (2176, 0, 0)
    assert result["native_city_id"] == 3 and result["unit_extent"] == [43, 43]
    assert result["founder_deleted_coordinates"] == [-600, -600]
    assert result["crt_state"] == state["crt"] == 0xFFF93677 and result["explored_tiles"] == 60
    assert result["memory_changes"] == [(seat, 1896, int(seat == 5), 2) for seat in range(1, 8)]
    assert state["city_counts"][5] == 3
    assert result["founder_changes"] == [
        (0, 33, 168), (1, 0, 253), (2, 47, 168), (3, 0, 253),
        (4, 0, 168), (5, 0, 253), (30, 46, 0),
    ]
    assert result["civ_record_changes"] == [
        (5, 22, 47, 54), (5, 112, 3, 4), (5, 224, 1, 0), (5, 384, 2, 3),
    ]
    assert result["map_changes"] == [
        (10658, 0, 160), (10664, 0, 160), (10892, 0, 160), (10898, 0, 160),
        (10904, 0, 160), (11132, 0, 160), (11138, 0, 160), (11141, 252, 244),
        (11144, 0, 160), (11150, 0, 160), (11153, 92, 84), (11372, 0, 160),
        (11377, 1, 2), (11378, 0, 160), (11381, 89, 81), (11384, 0, 160),
        (11612, 0, 160), (11618, 0, 160), (11624, 0, 160), (11630, 0, 160),
        (11852, 0, 160), (11858, 0, 160), (11864, 0, 160),
    ]
    return {"engine_boundary": boundary_hashes(state, units, cities), "founding": result}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn54-round-close.json").read_text())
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
        root, "human::staged_round::tests::installed_turn54_remaining_inputs_keep_saved_observation",
        "TOTENGINE_TURN54_CIV5_FOUNDING_EVIDENCE",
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
