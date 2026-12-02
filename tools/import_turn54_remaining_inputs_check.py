#!/usr/bin/env python3
"""Measure turn-54 Wait/Skip through the last ready unit.

Replay schema 55 to the checked human opening and run the prepared
native callbacks for all 32 prefixes, including the final selector
reset after slot 6. The engine supplies the preceding opponent orders.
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
from import_turn53_opening_check import boundary_identity
from import_turn_start_refresh_check import capture
from import_unit_setup_check import ACTIVE_SLOT, UNIT_RECORDS
from totctl import parse_rules


def run_case(orders, *, home, binary, path, rules, names, state, annual, turn=54):
    def probe(original, viewer, city_region):
        area, caches, units, cities = install_civ7_boundary(
            original, viewer, city_region, rules, names, state, active_civ=4, turn=turn)
        regions = [(CIV, STRIDE * 8), (UNIT_RECORDS, len(units)), (city_region[0], len(cities))]
        before = capture(original, caches, area)
        original.write(ACTIVE_SLOT, -1, "<h")
        original.write(0x5F46FC, 52, "<h")
        original.write(0x5F46F8, 8, "<h")
        picked = original.call(0x56CB3D, 0xffffffff, 1)
        trace = []
        prior_units = units
        prior_observation = before
        deferred = []
        statuses = {6: 2, 9: 0, 18: 4, 26: 0, 36: 0}
        for expected, order in zip((26, 36, 18, 9, 6), orders, strict=True):
            assert picked == expected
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
            assert result["explored_tiles"] == 60
            current_observation = capture(original, caches, area)
            expected_observation = prior_observation
            cache_changes = []
            scout = picked if order == "wait" else actor
            if turn == 56 and scout == 9:
                human_cache = bytearray(prior_observation["caches"][viewer - 1])
                assert human_cache[270] in (0, 1)
                if human_cache[270] == 0:
                    cache_changes.append([4, 270, 0, 1])
                    human_cache[270] = 1
                    expected_observation = {**prior_observation, "caches": prior_observation["caches"].copy()}
                    expected_observation["caches"][viewer - 1] = bytes(human_cache)
            assert current_observation == expected_observation
            changes = unit_changes(prior_units, after_callback)
            selector_changes = unit_changes(after_callback, now)
            if actor == 6:
                reset = [[slot, 7, statuses[slot] | 64, statuses[slot]] for slot in sorted(deferred)]
                next_slot = next((slot for slot in (9, 26, 36, 18) if slot in deferred), None)
                if order == "wait":
                    assert picked == (next_slot if next_slot is not None else 6)
                    assert changes == ([[6, 7, 2, 66], *reset] if deferred else [])
                    assert not selector_changes
                else:
                    assert picked == (next_slot if next_slot is not None else -1)
                    assert changes == [[6, 10, 0, 3]]
                    assert selector_changes == reset
            else:
                assert not selector_changes
                if order == "wait":
                    assert changes == [[actor, 7, statuses[actor], statuses[actor] | 64]]
                    deferred.append(actor)
                else:
                    assert changes == [[actor, 10, 0, 3]]
            assert result["observation_arguments"] == [[picked if order == "wait" else actor, 1]]
            trace.append({"slot": actor, "order": order, "focus": picked,
                          "callback": changes, "selector": selector_changes,
                          "observations": result["observation_arguments"]})
            if turn == 56:
                trace[-1]["cache_changes"] = cache_changes
            prior_units = now
            prior_observation = current_observation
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
    prior = json.loads((evidence / "import-turn54-opening.json").read_text())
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
        root, "human::staged_round::tests::installed_turn54_opening_and_stack_input_keep_saved_observation",
        "TOTENGINE_TURN54_OPENING_EVIDENCE",
    )
    assert (state["turn"], state["active"], state["human"], state["crt"]) == (54, 4, 4, 0xFFF93677)
    boundary = boundary_identity(state)
    assert boundary == prior["focus"]["engine_boundary"]
    run = partial(run_case, home=home, binary=binary, path=prior["source"]["path"],
                  rules=rules, names=names, state=state, annual=annual["annual_update"])
    with ProcessPoolExecutor(max_workers=args.jobs, mp_context=get_context("spawn")) as pool:
        cases = dict(pool.map(run, product(("wait", "skip"), repeat=5)))
    report = {
        "schema": 1, **{key: prior[key] for key in ("binary_sha256", "source", "rules", "city_names")},
        "engine_boundary": boundary, "cases": cases, "scope": __doc__.strip(),
    }
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
