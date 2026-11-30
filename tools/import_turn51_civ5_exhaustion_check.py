#!/usr/bin/env python3
"""Measure civ 5's two orders from the 60-tile turn-51 replay boundary.

Prepare the earlier native context, then substitute the engine's entire
surface, all seven memory arrays, the unit and city tables, treaty rows,
turn, active civ and CRT. Execute the two recorded orders consecutively.
The private inputs remain outside Git. The surrounding native turn and
the opponent's choice of these orders are outside this measurement.
"""
import argparse
import json
import os
from pathlib import Path

from unicorn import UC_HOOK_CODE

from import_event_tail_check import digest
from import_opponent_combat_view_check import CRT, TILES, run_attack
from import_opponent_trade_contact_check import entry
from import_phase_check import CIV, STRIDE, read
from import_round_close_check import prepare_round
from import_turn50_civ5_pair_check import engine_boundary
from import_turn_start_refresh_check import DRAW, capture, differences
from import_unit_setup_check import UNIT_RECORDS
from totctl import parse_rules


def install_boundary(original, viewer, city_region, rules, names, state, *, active_civ=5, turn=51):
    cpu = original.cpu
    area = read(original, 0x6705A4, "<h")
    entry(original, viewer, city_region, rules, names)
    assert (viewer, state["human"], state["active"], state["turn"]) == (4, 4, active_civ, turn)
    tiles = bytes(state["tiles"])
    memory = bytes(state["memory"])
    units = b"".join(map(bytes, state["units"]))
    cities = b"".join(map(bytes, state["cities"]))
    assert len(tiles) == 6 * area and len(memory) == 7 * area

    for address, value, form in [
        (0x607648, state["turn"], "<h"), (0x607655, state["active"], "<B"),
        (0x607666, len(state["units"]), "<h"), (0x607668, len(state["cities"]), "<h"),
        (CRT, state["crt"], "<I"),
    ]:
        original.write(address, value, form)
    cpu.mem_write(UNIT_RECORDS, units)
    cpu.mem_write(city_region[0], cities)
    cpu.mem_write(TILES, tiles)
    caches = [read(original, 0x5DEAD0 + 4 * civ, "<I") for civ in range(1, 8)]
    for index, pointer in enumerate(caches):
        cpu.mem_write(pointer, memory[index * area:(index + 1) * area])
    for civ, row in enumerate(state["diplomacy"]):
        for peer, treaty in enumerate(row):
            original.write(CIV + STRIDE * civ + 40 + 4 * peer, treaty, "<I")

    return area, caches, units, cities


def measure(original, viewer, city_region, rules, names, state):
    cpu = original.cpu
    area, caches, units, cities = install_boundary(original, viewer, city_region, rules, names, state)
    tiles, memory = bytes(state["tiles"]), bytes(state["memory"])

    def unit_records():
        raw = bytes(cpu.mem_read(UNIT_RECORDS, len(units)))
        return raw, raw[40 * 30:40 * 31]

    orders = []
    for direction in (0, 7):
        before = capture(original, caches, area)
        old_units, old_mover = unit_records()
        crt_draws = []
        hook = cpu.hook_add(UC_HOOK_CODE, lambda *_: crt_draws.append(read(original, CRT, "<I")),
                            begin=DRAW, end=DRAW)
        try:
            result, hosts, display, observed = run_attack(
                original, (30, direction, 3), memory_rects=True)
        finally:
            cpu.hook_del(hook)
        after = capture(original, caches, area)
        new_units, new_mover = unit_records()
        record_changes = differences(old_mover, new_mover)
        assert differences(old_units, new_units) == [
            [40 * 30 + offset, old, new] for offset, old, new in record_changes
        ]
        assert bytes(cpu.mem_read(city_region[0], len(cities))) == cities
        assert before["caches"][viewer - 1] == after["caches"][viewer - 1]
        assert all(sum(bool(mask & (1 << viewer)) for mask in view["tiles"][4::6]) == 60
                   for view in (before, after))
        assert result == 1 and list(new_mover[:4]) == [42, 0, 40, 0]
        tile_changes = differences(before["tiles"], after["tiles"])
        cache_changes = [[seat, *change] for seat, (old, new) in enumerate(
            zip(before["caches"], after["caches"], strict=True), 1)
            for change in differences(old, new)]
        if direction == 0:
            assert record_changes == [[0, 41, 42], [2, 41, 40], [10, 0, 3], [13, 4, 0]]
            assert tile_changes == [[9727, 0, 1], [9961, 1, 0]]
            assert cache_changes == [[5, 1621, 0, 1], [5, 1660, 1, 0]]
            assert observed == [[30, 1]] and not crt_draws
            assert before["crt"] == after["crt"] == 0xB48CB101
        else:
            assert record_changes == [[10, 3, 6]]
            assert not (tile_changes or cache_changes or observed)
            assert crt_draws == [0xB48CB101] and after["crt"] == 0x5487CFC0
        orders.append({
            "direction": direction, "native_return": result,
            "position": [42, 40], "mover_changes": record_changes,
            "tile_changes": tile_changes, "cache_changes": cache_changes,
            "observation_calls": observed, "crt_draws": crt_draws,
            "crt_before": before["crt"], "crt_after": after["crt"],
            "viewer_explored_tiles": 60, "viewer_cache_unchanged": True,
            "host_substitutes": hosts, "display_substitutes": display,
        })
    return {
        "engine_boundary": {
            "turn": state["turn"], "active_civ": state["active"], "human": state["human"],
            "units": len(state["units"]), "cities": len(state["cities"]),
            "units_sha256": digest(units), "cities_sha256": digest(cities),
            "tile_fields_sha256": digest(tiles), "memory_sha256": digest(memory),
        },
        "orders": orders,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn51-east.json").read_text())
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
        root, "human::staged_round::tests::installed_turn51_city_to_field_stack_replays",
        "TOTENGINE_TURN51_CIV5_EVIDENCE",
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
