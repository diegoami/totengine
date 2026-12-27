#!/usr/bin/env python3
"""Ground that a scenario's rules bar to units ("yes" in the last column of @TERRAIN, the byte 0x66f8c6 + 24 * terrain is -2):
what the original's unit AI makes of it when it looks around, from the unpatched civ2.bak under Unicorn. The probes of these
places kept all land open.

* `look`   0x5110d3, a unit's search for a city site or a village beside it (tools/ai_rest_site_check.py), with the question
           whether a village stands there, 0x57093f, run unchanged: it says no on barred ground;
* `coast`  0x5057b1, the direction a ship follows a coast in (tools/explore_dir_check.py);
* `target` 0x5156f5, the land a ship with a hold sets out for (tools/ai_ferry_explore_check.py).

The contexts are those tools' with some terrains barred at random; the lines are theirs, with `kind` before and
`bars:MASK` (and `seed:N` for the villages) behind the inputs.

  CIVTOT_HOME=... python3 tools/barred_ground_check.py --report docs/evidence/barred-ground.json \\
      --vectors docs/evidence/barred-ground-vectors.txt
"""
import argparse
import hashlib
import json
import os
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ai_ferry_explore_check as target  # noqa: E402
import ai_rest_site_check as look  # noqa: E402
import air_units_check as au  # noqa: E402
import explore_dir_check as coast  # noqa: E402
import pillage_check as pc  # noqa: E402

LANDING, HUTS, SEED = 0x66F8C6, 0x5F5ED6, 0x6705A8
KINDS = {"look": 1500, "coast": 1000, "target": 1000}


class Looker(look.Original):
    """With the village test unchanged."""
    def _hut(self, *_):
        pass

    def run_part(self, locals_, hut=0):
        bar(self, self.bars)
        self.w(HUTS, 1, "<B")
        self.w(SEED, self.villages, "<H")
        return super().run_part(locals_, hut)


def bar(o, bars):
    for terrain in range(16):
        o.w(LANDING + 24 * terrain, -2 if bars >> terrain & 1 else -1, "<b")


def some(rng):
    return sum(1 << t for t in range(10) if rng.random() < 0.35)


def with_tail(line, tail):
    case, outcome = line.split(" -> ", 1)
    return f"{case} {tail} -> {outcome}"


def looks(binary, count):
    o, rng, slots = Looker(binary), random.Random("barred look"), random.Random("barred slots")
    for _ in range(count):
        case = look.random_case(rng, slots)
        for at in case["terrain"]:                      # land of all kinds
            if case["terrain"][at] != au.OCEAN:
                case["terrain"][at] = rng.randrange(10)
        case["hut"] = 0
        if rng.random() < 0.5:
            case["role"] = rng.choice((0, 1))
            case["head_value"], case["busy"] = rng.choice((8, 12)), 0
        o.bars, o.villages = some(rng), rng.randrange(1 << 16)
        line, (stop, *_) = look.run_case(o, case)
        yield with_tail(line, f"bars:{o.bars:x} seed:{o.villages}"), stop


def coasts(binary, count):
    o, rng = pc.Original(binary), random.Random("barred coast")
    call = o.call
    for _ in range(count):
        case = coast.random_case(rng)
        for at in case["terrain"]:
            if case["terrain"][at] != au.OCEAN:
                case["terrain"][at] = rng.randrange(10)
        bars = some(rng)

        def barred(routine, *args):                     # after the case's own setup, which bars the ocean alone
            bar(o, bars)
            return call(routine, *args)
        o.call = barred
        line, answer = coast.run_case(o, case)
        yield with_tail(line, f"bars:{bars:x}"), str(answer)


def targets(binary, count):
    o, rng = target.Original(binary), random.Random("barred target")
    for _ in range(count):
        case = target.random_case(rng)
        bars = some(rng)
        case["landing"] = {t: 0xFE if bars >> t & 1 else 0xFF for t in range(16)}
        case["draws"] = [rng.randrange(40) for _ in range(30)]
        line, _ = target.run_case(o, case)
        yield with_tail(line, f"bars:{bars:x}"), "a go-to" if "goto:" in line else "none"


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    args = parser.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    lines, answers = [], {}
    for kind, run in (("look", looks), ("coast", coasts), ("target", targets)):
        answers[kind] = {}
        for line, answer in run(binary, KINDS[kind]):
            lines.append(f"{kind} {line}")
            answers[kind][answer] = answers[kind].get(answer, 0) + 1
    text = "# kind, then the line of the tool named in tools/barred_ground_check.py with the terrains barred (hexadecimal, a bit each)\n" + "\n".join(lines) + "\n"
    report = {"binary_sha256": hashlib.sha256(binary).hexdigest(), "evidence": "native probe",
              "command": "python3 tools/barred_ground_check.py --report docs/evidence/barred-ground.json --vectors docs/evidence/barred-ground-vectors.txt",
              "cases": KINDS, "answers": {k: dict(sorted(v.items())) for k, v in answers.items()},
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(), "scope": __doc__.strip()}
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in ("cases", "answers")}))


if __name__ == "__main__":
    main()
