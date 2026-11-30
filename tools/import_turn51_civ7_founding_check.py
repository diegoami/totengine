#!/usr/bin/env python3
"""Measure civ 7's turn-51 founding from the actual 60-tile replay.

Supply the replay's surface, memories, records, treaty rows, city counts,
technologies and CRT to the prepared native context. Execute the single
supplied founding callback. The raw export and native city name stay private.
The surrounding native turn and AI scheduling are outside the probe.
"""
import argparse
import json
import os
from pathlib import Path

from import_event_tail_check import digest
from import_opponent_founding_check import run_prepared_founding
from import_phase_check import CIV, STRIDE
from import_round_close_check import prepare_round
from import_turn50_civ5_pair_check import engine_boundary
from import_turn51_civ5_exhaustion_check import install_boundary
from totctl import parse_rules


def measure(original, viewer, city_region, rules, names, state):
    _, _, units, cities = install_boundary(
        original, viewer, city_region, rules, names, state, active_civ=7)
    original.cpu.mem_unmap(0x900000, 4096)  # the earlier prepared founding left its token mapped
    original.write(0x5D156C, 0, "<B")
    original.write(0x6031B8, 1, "<h")
    for civ, (count, techs) in enumerate(zip(state["city_counts"], state["techs"], strict=True)):
        original.write(CIV + STRIDE * civ + 112, count, "<h")
        original.cpu.mem_write(CIV + STRIDE * civ + 96, bytes(techs))
    for advance in range(100):
        mask = sum(((techs[advance // 8] >> (advance % 8)) & 1) << civ
                   for civ, techs in enumerate(state["techs"]))
        original.write(0x6076d2 + advance, mask, "<B")

    result = run_prepared_founding(original, viewer, city_region, rules, names, 7, 4)
    assert state["city_counts"][7] == 2
    assert (result["turn"], result["founder"], result["location"]) == (51, 4, (16, 46))
    assert (result["city_slot"], result["city_owner"], result["city_size"]) == (12, 7, 1)
    assert (result["city_flags"], result["native_build"], result["native_worked"]) == (128, 0, 0)
    assert result["native_city_id"] == 3
    assert result["founder_deleted_coordinates"] == [-800, -800]
    assert result["founder_changes"] == [
        (0, 16, 224), (1, 0, 252), (2, 46, 224), (3, 0, 252), (4, 0, 224), (5, 0, 252), (30, 5, 0),
    ]
    assert result["unit_extent"] == [43, 43]
    assert result["crt_state"] == 0x075B2BB5 and result["explored_tiles"] == 60
    assert result["memory_changes"] == [(seat, 1848, int(seat == 7), 2) for seat in range(1, 8)]
    assert result["map_changes"] == [
        (10370, 0, 224), (10610, 0, 224), (10616, 0, 224), (10838, 0, 224),
        (10844, 0, 224), (10850, 0, 224), (10856, 0, 224), (10865, 254, 246),
        (11084, 0, 224), (11089, 1, 2), (11090, 0, 224), (11093, 125, 117),
        (11096, 0, 224), (11099, 125, 117), (11105, 125, 117), (11318, 0, 224),
        (11324, 0, 224), (11330, 0, 224), (11336, 0, 224), (11339, 253, 245),
        (11564, 0, 224), (11570, 0, 224), (11576, 0, 224), (11579, 90, 82),
        (11804, 0, 224), (11810, 0, 224),
    ]
    assert result["civ_record_changes"] == [(7, 22, 28, 51), (7, 112, 2, 3), (7, 224, 1, 0), (7, 384, 2, 3)]
    return {
        "engine_boundary": {
            "turn": state["turn"], "active_civ": state["active"], "human": state["human"],
            "unit_records_sha256": digest(units), "city_records_sha256": digest(cities),
            "tile_fields_sha256": digest(bytes(state["tiles"])),
            "memory_sha256": digest(bytes(state["memory"])),
        },
        "founding": result,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn51-civ5-combat.json").read_text())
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
        root, "human::staged_round::tests::installed_turn51_civ5_combat_retains_60_tiles_and_replays",
        "TOTENGINE_TURN51_CIV7_FOUNDING_EVIDENCE",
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
