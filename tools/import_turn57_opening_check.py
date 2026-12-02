#!/usr/bin/env python3
"""Measure the turn-57 opening after selecting project 9.

Replay schema 69 through the research choice. Run the prepared native
selector over the surface and execute all 32 five-order Wait/Skip prefixes.
The engine supplies the preceding opponent orders and research selection.
"""
import argparse
from concurrent.futures import ProcessPoolExecutor
from functools import partial
from itertools import product
import json
from multiprocessing import get_context
import os
from pathlib import Path

from import_event_tail_check import digest
from import_first_order_check import execute
from import_phase_check import CIV, STRIDE
from import_round_close_check import prepare_round
from import_turn50_civ5_pair_check import engine_boundary
from import_turn51_civ7_stack_check import install_civ7_boundary
from import_turn52_round_close_check import unit_changes
from import_turn53_opening_check import boundary_identity, measure_focus
from import_turn_start_refresh_check import capture, differences
from import_unit_setup_check import ACTIVE_SLOT, UNIT_RECORDS
from totctl import parse_rules


def run_case(orders, *, home, binary, path, rules, names, state, annual):
    def probe(original, viewer, city_region):
        area, caches, units, cities = install_civ7_boundary(
            original, viewer, city_region, rules, names, state, active_civ=4, turn=state["turn"])
        regions = [(CIV, STRIDE * 8), (UNIT_RECORDS, len(units)), (city_region[0], len(cities))]
        before = capture(original, caches, area)
        original.write(ACTIVE_SLOT, -1, "<h")
        original.write(0x5F46FC, 52, "<h")
        original.write(0x5F46F8, 8, "<h")
        picked = original.call(0x56CB3D, 0xffffffff, 1)
        trace = []
        prior_units = units
        prior = before
        for expected, order in zip((26, 36, 18, 9, 6), orders, strict=True):
            assert picked == expected, (orders, expected, picked)
            raw = state["units"][picked]
            original.write(ACTIVE_SLOT, picked, "<h")
            original.write(0x5F46FC, int.from_bytes(bytes(raw[:2]), "little"), "<h")
            original.write(0x5F46F8, int.from_bytes(bytes(raw[2:4]), "little"), "<h")
            original.write(0x67A6E8, 1, "<I")
            result = execute(original, viewer, regions, ord("w" if order == "wait" else " "),
                             return_address=0x100040)
            after_callback = bytes(original.cpu.mem_read(UNIT_RECORDS, len(units)))
            actor, picked = picked, (result["after"]["active_slot"] if order == "wait"
                                  else original.call(0x56CB3D, picked, 1))
            now = bytes(original.cpu.mem_read(UNIT_RECORDS, len(units)))
            after = capture(original, caches, area)
            assert result["explored_tiles"] == 60
            assert after == prior
            trace.append({
                "slot": actor, "order": order, "focus": picked,
                "callback": unit_changes(prior_units, after_callback),
                "selector": unit_changes(after_callback, now),
                "observations": result["observation_arguments"],
                "explored": result["explored_tiles"], "crt": [prior["crt"], after["crt"]],
                "tile_changes": differences(prior["tiles"], after["tiles"]),
                "cache_changes": [[seat, *change] for seat, (old, new) in enumerate(
                    zip(prior["caches"], after["caches"], strict=True), 1)
                    for change in differences(old, new)],
            })
            prior_units, prior = now, after
        return trace
    prepared, result = prepare_round(home, binary, path, rules, probe)
    assert prepared["annual_update"] == annual
    return "_".join(orders), result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--jobs", type=int, choices=range(1, 9), default=4)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn57-annual.json").read_text())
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
        root, "human::staged_round::tests::installed_turn57_human_discovery_keeps_saved_observation",
        "TOTENGINE_TURN57_POST_CHOICE_EVIDENCE",
    )
    assert (state["turn"], state["active"], state["human"], state["crt"]) == (57, 4, 4, 0x792C6113)
    boundary = boundary_identity(state)
    prepared, focus = prepare_round(
        home, binary, prior["source"]["path"], rules,
        lambda original, viewer, city: measure_focus(
            original, viewer, city, rules, names, state, turn=57),
    )
    assert prepared["annual_update"] == annual["annual_update"]
    assert focus["engine_boundary"] == boundary
    assert focus["raster_fnv64"] == "e25712065c3cbbaa"
    assert focus["anchors"][0] == [52, 8, 26]
    run = partial(run_case, home=home, binary=binary, path=prior["source"]["path"],
                  rules=rules, names=names, state=state, annual=annual["annual_update"])
    with ProcessPoolExecutor(max_workers=args.jobs, mp_context=get_context("spawn")) as pool:
        cases = dict(pool.map(run, product(("wait", "skip"), repeat=5)))
    report = {
        "schema": 1, **{key: prior[key] for key in ("binary_sha256", "source", "rules", "city_names")},
        "engine_boundary": boundary, "focus": focus, "cases": cases, "scope": __doc__.strip(),
    }
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
