#!/usr/bin/env python3
"""Measure turn-54 human focus and field stack inputs.

Replay schema 54 to the human opening after civ 2’s founding. Measure the
prepared native selector across the surface and execute both orders on
slots 26 and 36. The replay supplies the preceding engine-policy orders.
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
from import_round_close_check import prepare_round
from import_turn50_civ5_pair_check import engine_boundary
from import_turn53_field_input_check import measure
from import_turn53_opening_check import measure_focus
from totctl import parse_rules


def run_case(orders, *, home, binary, path, rules, names, state, annual):
    def probe(original, viewer, city_region):
        if not orders:
            return measure_focus(original, viewer, city_region, rules, names, state, turn=54)
        return measure(original, viewer, city_region, rules, names, state, orders, turn=54)

    prepared, result = prepare_round(home, binary, path, rules, probe)
    assert prepared["annual_update"] == annual
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--jobs", type=int, choices=range(1, 9), default=4)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn54-civ2-founding.json").read_text())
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
        root, "human::staged_round::tests::installed_turn54_civ2_founding_keeps_saved_observation",
        "TOTENGINE_TURN54_OPENING_EVIDENCE",
    )
    assert (state["turn"], state["active"], state["human"], state["crt"]) == (54, 4, 4, 0xFFF93677)
    orders = list(product(("wait", "skip"), repeat=2))
    run = partial(run_case, home=home, binary=binary, path=prior["source"]["path"],
                  rules=rules, names=names, state=state, annual=annual["annual_update"])
    with ProcessPoolExecutor(max_workers=args.jobs, mp_context=get_context("spawn")) as pool:
        focus, *results = pool.map(run, [(), *orders])
    report = {
        "schema": 1, **{key: prior[key] for key in ("binary_sha256", "source", "rules", "city_names")},
        "focus": focus, "cases": {"_".join(key): value for key, value in zip(orders, results, strict=True)},
        "scope": __doc__.strip(),
    }
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
