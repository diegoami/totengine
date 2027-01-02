"""Do the partners still play the games they were judged by? A change of a common fix or of a skill can change a program that nobody had in mind;
then its figure in docs/play/players.json no longer holds, and it needs a judgement of its own.

check_partners.py [NAME ...]      plays the program of each record below on its seed and compares every order; some minutes

It needs CIVTOT_HOME with the scenarios and `cargo build --release -p totui --example seat`. A scenario that is not installed is passed over and named.
"""
import importlib
import json
import os
import sys
from concurrent.futures import ProcessPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
PLAY = os.path.join(os.path.dirname(os.path.dirname(HERE)), "docs", "play")
RECORDS = {
    "tweaks.ae1200": "ae1200/orders/babylonians-52449.orders",
    "tweaks.civil_war_south": "civil-war-south/program-seed28601.orders",
    "tweaks.rise_of_rome": "rise-of-rome/prince-orders/ptolemy-judged-52104.orders",
    "tweaks.fall_rome_vandals": "nearest-sides/orders/vandals-57403.orders",
    "tweaks.american_revolution": "american-revolution/orders/americans-guards-54525.orders",
    "tweaks.rise_of_rome_wonders": "rise-of-rome/wonder-orders/seleucids-53502.orders",
}


def differs(name):
    """None if the program plays its record, else a sentence."""
    with open(os.path.join(PLAY, RECORDS[name])) as f:
        record = json.load(f)
    if not os.path.exists(os.path.join(os.environ.get("CIVTOT_HOME", ""), record["scenario"])):
        return f"passed over, {record['scenario']} is not installed"
    p = importlib.import_module(name).PLAYER(record["scenario"], record["civ"], record["seed"], difficulty=record["difficulty"], barbarians=record["barbarian_level"])
    end = p.play()
    p.close()
    n = next((i for i, (a, b) in enumerate(zip(p.orders, record["orders"])) if a != b), min(len(p.orders), len(record["orders"])))
    if n < max(len(p.orders), len(record["orders"])):
        return f"PLAYS OTHERWISE from order {n} of {len(record['orders'])} on: it needs a new judgement"
    return None if end.get("board") == record["board"] else "PLAYS OTHERWISE: the same orders and another board"


def main():
    wanted = sys.argv[1:] or list(RECORDS)
    with ProcessPoolExecutor() as pool:
        told = list(zip(wanted, pool.map(differs, wanted)))
    for name, why in told:
        print(f"{name}: {why or 'plays its judged game, order for order'}")
    sys.exit(any("OTHERWISE" in (why or "") for _, why in told))


if __name__ == "__main__":
    main()
