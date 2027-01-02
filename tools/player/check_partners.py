"""Do the partners still play the games they were judged by? A change of a common fix or of a skill can change a program that nobody had in mind;
then its figure in docs/play/players.json no longer holds, and it needs a judgement of its own.

check_partners.py [NAME ...]      plays the program of each record below on its seed and compares every order; some minutes. Several records each: a change may touch one game and not another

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
    # One game is not enough: on 2 January 2027 a change altered this program in other games and left the first record as it was.
    "tweaks.ae1200": [f"ae1200/orders/{game}.orders" for game in ("babylonians-52449", "babylonians-52469", "egyptians-52404", "sea-peoples-52427", "assyrians-52479", "greeks-52497")],
    "tweaks.civil_war_south": [f"civil-war-south/program-seed{n}.orders" for n in (28601, 28604, 28607)],
    "tweaks.rise_of_rome": ["rise-of-rome/prince-orders/ptolemy-judged-52104.orders"],
    "tweaks.fall_rome_vandals": [f"nearest-sides/orders/vandals-{n}.orders" for n in (57403, 57413, 57421)],
    "tweaks.american_revolution": [f"american-revolution/orders/{game}.orders" for game in ("americans-guards-54525", "americans-guards-54530", "americans-guards-54540", "french-54303")],
    "tweaks.rise_of_rome_wonders": [f"rise-of-rome/wonder-orders/{game}.orders" for game in ("seleucids-53502", "seleucids-53503", "carthage-53204", "carthage-53212", "romans-53101")],
    "tweaks.jihad_byzantines": ["nearest-sides-2/orders/byzantines-59614.orders"],
    "tweaks.fall_rome_west_romans": [f"nearest-sides-2/orders/west-romans-{n}.orders" for n in (59114, 59123)],
    "tweaks.east_wind_prince": [f"nearest-sides-2/orders/japanese-{n}.orders" for n in (58209, 58217)],
    "tweaks.standard_games": [f"standard-games/program-seed{n}.orders" for n in (66010, 66026, 66022, 66048, 66034)],
    "tweaks.rise_of_rome_peace": [f"rise-of-rome/peace-orders/{game}.orders" for game in ("macedonians-53301", "macedonians-53307", "seleucids-53525", "seleucids-53531")],
}


def differs(job):
    """None if the program plays this record of it, else a sentence."""
    name, path = job
    with open(os.path.join(PLAY, path)) as f:
        record = json.load(f)
    if not record["scenario"].startswith("new:") and not os.path.exists(os.path.join(os.environ.get("CIVTOT_HOME", ""), record["scenario"])):
        return f"passed over, {record['scenario']} is not installed"
    p = importlib.import_module(name).PLAYER(record["scenario"], record["civ"], record["seed"], difficulty=record["difficulty"], barbarians=record["barbarian_level"])
    end = p.play()
    p.close()
    n = next((i for i, (a, b) in enumerate(zip(p.orders, record["orders"])) if a != b), min(len(p.orders), len(record["orders"])))
    if n < max(len(p.orders), len(record["orders"])):
        return f"PLAYS OTHERWISE from order {n} of {len(record['orders'])} on: it needs a new judgement"
    return None if end.get("board") == record["board"] else "PLAYS OTHERWISE: the same orders and another board"


def main():
    wanted = [(name, path) for name in sys.argv[1:] or RECORDS for path in RECORDS[name]]
    with ProcessPoolExecutor() as pool:
        told = list(zip(wanted, pool.map(differs, wanted)))
    for (name, path), why in told:
        print(f"{name}, {os.path.basename(path)}: {why or 'plays its judged game, order for order'}")
    sys.exit(any("OTHERWISE" in (why or "") for _, why in told))


if __name__ == "__main__":
    main()
