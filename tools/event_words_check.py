#!/usr/bin/env python3
"""Which words of an event file mean "anybody" (#866), executed from the unpatched civ2.bak under Unicorn.

Each context is an Events.txt body written here, with a name or a wildcard in every place that takes one, in
any case. The original's own parser 0x4d3e44 reads it, so the lookups of a civ 0x4d1240, a unit type 0x4d139e
and a city run as they are; then the trigger's own evaluator is asked with one happening, or the dispatcher
0x4d3ae8 runs the action. Out come the records that act, in order, with the two parties they act for, or whom
the action reaches.

Run unchanged: parser, lookups, evaluators, the @AND gate 0x575cbe, dispatcher, the actions up to their effect.
Replaced: what tools/no_schism_check.py replaces for the parser; the unit types' names (0x42095e, made-up ones);
who knows an advance (0x49c820); whether a place is on the map (0x4030f0: yes); and the effects, recorded with their civs: the grant 0x49dedf, the loss
0x4a2363, the war 0x53ac50 and CreateUnit's test of a place 0x57073a. The vectors hold texts written by this file
and numbers only.

  CIVTOT_HOME=... python3 tools/event_words_check.py --report docs/evidence/event-words.json \\
      --vectors docs/evidence/event-words-vectors.txt
"""
import argparse
import hashlib
import json
import os
import random
from pathlib import Path

import no_schism_check as events

ATTACKER, DEFENDER, TYPES, TYPE_NAME = 0x1C, 0x20, 0x5F4700, 0x42095E
UNIT_NAMES, CITY_NAME, HUMANS = 0x202000, 0x200100, 0x60765B
KNOWS, GRANT, LOSS, WAR, PLACE, ON_MAP = 0x49C820, 0x49DEDF, 0x4A2363, 0x53AC50, 0x57073A, 0x4030F0
# Type 12 and a city bear the civs' wildcard as their name; type 41 bears the name of type 7.
UNITS = [f"Unit {i}" for i in range(80)]
UNITS[12], UNITS[41] = "Anybody", "Unit 7"
CITIES = ("Reds Town", "Anybody", "Anyunit", "Old Harbour")
WILD = ("ANYBODY", "ANYUNIT", "ANYCITY", "ANYONE", "ANYTHING", "SOMEBODY", "EVERYBODY", "TriggerAttacker", "TriggerDefender",
        "Nobody Here")
OWN = {"civ": "ANYBODY", "unit": "ANYUNIT", "city": "ANYCITY"}
NAMES = {"civ": events.CIVS, "unit": tuple(UNITS), "city": CITIES}
# trigger: (evaluator, the places that take a name, the lines that follow them)
TRIGGERS = {
    "UNITKILLED": (0x4D32F7, (("unit", "unit"), ("attacker", "civ"), ("defender", "civ")), ()),
    "CITYTAKEN": (0x4D399D, (("city", "city"), ("attacker", "civ"), ("defender", "civ")), ()),
    "NEGOTIATION": (0x4D3450, (("talker", "civ"), ("listener", "civ")), ()),
    "RECEIVEDTECHNOLOGY": (0x4D306F, (("receiver", "civ"),), ("technology=5",)),
    "CHECKFLAG": (0x574C3E, (("who", "civ"),), ("flag=3", "state=on")),
}


class Original(events.Original):
    def __init__(self, binary):
        super().__init__(binary)
        data = bytearray(self.data)
        for i, name in enumerate(UNITS):
            at = TYPES + 40 * i - self.window[0]
            data[at:at + 4] = i.to_bytes(4, "little")
        self.data, self.reached, self.knowing = bytes(data), [], 0
        self.hook(TYPE_NAME, lambda *_: self.back(UNIT_NAMES + 0x40 * self.args(1)[0]))
        self.hook(KNOWS, lambda *_: self.back(self.knowing >> self.args(1)[0] & 1))
        for address, count, what in ((GRANT, 1, "grant"), (LOSS, 1, "loss"), (WAR, 2, "war")):
            self.hook(address, lambda *_, n=count, what=what: self.reach(what, self.args(n)))
        self.hook(PLACE, lambda *_: self.place())
        self.hook(ON_MAP, lambda *_: self.back(1))
        for i, name in enumerate(UNITS):
            self.cpu.mem_write(UNIT_NAMES + 0x40 * i, name.encode() + b"\0")
        self.cpu.ctl_flush_tb()

    def reach(self, what, args):
        self.reached.append((what, *args))
        self.back(0)

    def place(self):
        """CreateUnit asks whether (x, y) can hold the type; no here, so nothing is made. Its owner is a local."""
        from unicorn.x86_const import UC_X86_REG_EBP
        self.reached.append(("create", self.r(self.cpu.reg_read(UC_X86_REG_EBP) - 0xC), self.args(3)[2]))
        self.back(0)

    def dispatched(self):
        record = self.args(1)[0]
        self.log.append((self.records.index(record), self.r(record + ATTACKER), self.r(record + DEFENDER)))

    def flags(self):
        """The eight flag words, kept in the @INITFLAG record."""
        for record in self.records:
            if self.r(record + 9, "<B") & 8:
                return record + 0x88
        return None


def written(rng, word):
    word = rng.choice((word, word, word.upper(), word.lower(), "".join(rng.choice((c.upper(), c.lower())) for c in word)))
    return word + rng.choice(("", "", "", " ", " ; a comment"))


def pick(rng, kind, actual):
    """A word for one place: the thing that happens, the place's own wildcard, another word, another name."""
    roll = rng.random()
    if roll < 0.4:
        word = NAMES[kind][actual]
    elif roll < 0.7:
        word = OWN[kind]
    elif kind == "unit" and rng.random() < 0.97:              # any other word here makes the parser refuse the file
        word = rng.choice((UNITS[actual // 10], rng.choice(UNITS)))        # "Unit 1" must not mean "Unit 18"
    elif roll < 0.87:
        word = rng.choice(WILD)
    else:
        word = rng.choice(NAMES[rng.choice((kind, kind, "unit", "civ"))])
    return written(rng, word)


def named(trigger, place, word):
    return [f"{place}={word}", *([f"{place}type=HumanOrComputer"] if trigger == "NEGOTIATION" else [])]


def trigger_case(rng, trigger):
    _, places, rest = TRIGGERS[trigger]
    happens = {"unit": rng.choice((3, 7, 12, 41, rng.randrange(80))), "city": rng.randrange(len(CITIES))}
    civs = dict(zip(("attacker", "defender"), rng.sample(range(8), 2)))
    civs["talker"], civs["listener"] = civs["attacker"], civs["defender"]
    masks = [rng.randrange(256) for _ in range(2)]                    # who knows the advance or has the flag; who lives
    blocks, words = [], []
    for number in range(rng.randint(1, 4)):
        lines = [trigger]
        for place, kind in places:
            actual = civs.get(place, rng.randrange(8)) if kind == "civ" else happens[kind]
            word = pick(rng, kind, actual)
            words.append((place, kind, word))
            lines += named(trigger, place, word)
        blocks.append(events.event([[*lines, *rest]], events.money(number + 1, "TriggerDefender")))
    if trigger == "CHECKFLAG":
        blocks.insert(0, "@INITFLAG")
    return {"text": "\n".join(blocks), "words": words, "unit": happens["unit"], "city": happens["city"], "attacker": civs["attacker"],
            "defender": civs["defender"], "has": masks[0], "alive": masks[1] | rng.choice((0, 0xFF))}


def ask(o, trigger, case):
    """The records that act: (event, attacker, defender)."""
    accepted = o.parse(case["text"])
    if not accepted:
        return None
    o.log, o.knowing = [], case["has"]
    o.w(events.ALIVE, case["alive"], "<B")
    o.w(HUMANS, 2, "<B")
    first = 0
    if flags := o.flags():
        first = 1
        for civ in range(8):
            o.w(flags + 4 * civ, 8 * (case["has"] >> civ & 1))
    o.cpu.mem_write(CITY_NAME, CITIES[case["city"]].encode() + b"\0")
    a, d = case["attacker"], case["defender"]
    args = {"UNITKILLED": (case["unit"], a, d), "CITYTAKEN": (CITY_NAME, a, d, 0), "NEGOTIATION": (a, d)}.get(trigger, ())
    o.call(TRIGGERS[trigger][0], *args, this=events.EVENTS)
    return [(i - first, x, y) for i, x, y in o.log]


# action: (the places that take a name, the lines before and after them)
ACTIONS = {
    "CHANGEMONEY": ((("receiver", "civ"),), ("amount=50",), ()),
    "GIVETECHNOLOGY": ((("receiver", "civ"),), (), ("technology=5",)),
    "TAKETECHNOLOGY": ((("whom", "civ"),), (), ("technology=5",)),
    "MAKEAGGRESSION": ((("who", "civ"), ("whom", "civ")), (), ()),
    "CREATEUNIT": ((("unit", "unit"), ("owner", "civ")), (), ("veteran=no", "homecity=none", "locations", "5,5", "endlocations")),
    "FLAG": ((("who", "civ"),), (), ("flag=3", "state=on")),
}


def action_case(rng, action):
    places, before, after = ACTIONS[action]
    attacker, defender = rng.sample(range(8), 2)
    lines, words = [action, *before], []
    for place, kind in places:
        if kind == "civ" and rng.random() < 0.25:
            word = written(rng, rng.choice(("TriggerAttacker", "TriggerDefender", "TriggerReceiver")))
        else:
            word = pick(rng, kind, rng.randrange(len(NAMES[kind])))
        words.append((place, kind, word))
        lines.append(f"{place}={word}")
    text = events.event([events.killed("ANYBODY")], [*lines, *after])
    return {"text": "@INITFLAG\n" + text if action == "FLAG" else text, "words": words, "attacker": attacker, "defender": defender}


def act(o, action, case):
    """Whom the action reaches: a list of tuples of numbers."""
    if not o.parse(case["text"]):
        return None
    record, flags = o.records[-1], o.flags()
    o.log, o.reached = [], []
    o.w(events.ALIVE, 0xFF, "<B")
    o.w(record + ATTACKER, case["attacker"])
    o.w(record + DEFENDER, case["defender"])
    o.call(events.DISPATCH, record, this=events.EVENTS)
    if action == "CHANGEMONEY":
        return [(c,) for c in range(8) if o.r(events.GOLD + events.CIV * c) != 1000]
    if action == "FLAG":
        return [(c,) for c in range(8) if o.r(flags + 4 * c)]
    return [row[1:] for row in o.reached]


def directed(o):
    """Every word in every place, everything else met: which act, in upper, lower and mixed case alike."""
    out = {}
    words = [*WILD, "TriggerReceiver", ""]
    for trigger, (_, places, rest) in TRIGGERS.items():
        for place, kind in places:
            acts = []
            for word in words:
                results = set()
                for form in (word, word.upper(), word.lower(), word.title()):
                    lines = [trigger, *rest]
                    for q, k in reversed(places):
                        lines[1:1] = named(trigger, q, form if q == place else NAMES[k][happens(q, k)])
                    text = events.event([lines], events.money(1, "Reds"))
                    case = {"text": "@INITFLAG\n" + text if trigger == "CHECKFLAG" else text, "unit": 3, "city": 0,
                            "attacker": 1, "defender": 2, "has": 0xFF, "alive": 0xFF}
                    rows = ask(o, trigger, case)
                    results.add("the parser refuses the file" if rows is None else len(rows))
                assert len(results) == 1, (trigger, place, word, results)
                if result := results.pop():
                    acts.append(word if result == 1 else f"{word} ({result} times)" if isinstance(result, int) else f"{word or 'nothing'}: {result}")
            out[f"{trigger} {place}="] = acts
    for action, (places, before, after) in ACTIONS.items():
        for place, _ in places:
            acts = []
            for word in words:
                lines = [action, *before, *(f"{q}={word if q == place else NAMES[k][3]}" for q, k in places), *after]
                text = "@INITFLAG\n" + events.event([events.killed("ANYBODY")], lines)
                rows = act(o, action, {"text": text, "attacker": 1, "defender": 2})
                if rows is None or rows:
                    acts.append(f"{word or 'nothing'}: " + ("the parser refuses the file" if rows is None else str([list(r) for r in rows])))
            out[f"{action} {place}="] = acts
    return out


def happens(place, kind):
    return {"unit": 3, "city": 0}.get(kind, 2 if place in ("defender", "listener") else 1)


def negotiators(o):
    """talkertype= beside talker=Anybody and beside a name, for a person's civ 1 and a computer's civ 2."""
    out = {}
    for word in ("Anybody", "the talker's name"):
        for form in ("Human", "Computer", "HumanOrComputer"):
            for talker, who in ((1, "a person talks"), (2, "a computer talks")):
                name = "Anybody" if word == "Anybody" else events.CIVS[talker]
                lines = ["NEGOTIATION", f"talker={name}", f"talkertype={form}", "listener=Greens", "listenertype=HumanOrComputer"]
                case = {"text": events.event([lines], events.money(1, "Reds")), "unit": 3, "city": 0, "attacker": talker, "defender": 3,
                        "has": 0, "alive": 0xFF}
                out[f"talker={word}, talkertype={form}, {who}"] = "acts" if ask(o, "NEGOTIATION", case) else "does not act"
    return out


HEADER = ("# T trigger attacker defender unit_type city holders living_civs text -> event:attacker:defender of each record that acts\n"
          "# A action attacker defender text -> the civs reached (CREATEUNIT: owner:unit type; MAKEAGGRESSION: who:whom)\n"
          "# In a text | ends a line. Unit types are 'Unit <number>', but 12 is 'Anybody' and 41 'Unit 7'.\n")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=500, help="contexts for each trigger and each action")
    p.add_argument("--seed", type=int, default=866)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, rng, lines, refused = Original(binary), random.Random(a.seed), [], []
    tally = {}
    show = lambda rows: " ".join(":".join(map(str, r)) for r in rows) or "-"
    flat = lambda text: text.replace("\n", "|")
    for trigger in TRIGGERS:
        fired = 0
        for _ in range(a.count):
            case = trigger_case(rng, trigger)
            rows = ask(o, trigger, case)
            if rows is None:
                refused.append(flat(case["text"]))
                continue
            fired += bool(rows)
            lines.append(f"T\t{trigger}\t{case['attacker']}\t{case['defender']}\t{case['unit']}\t{case['city']}\t{case['has']}\t"
                         f"{case['alive']}\t{flat(case['text'])}\t{show(rows)}")
        tally[trigger] = {"contexts": a.count, "something acts": fired}
    for action in ACTIONS:
        reached = 0
        for _ in range(a.count):
            case = action_case(rng, action)
            rows = act(o, action, case)
            if rows is None:
                refused.append(flat(case["text"]))
                continue
            reached += bool(rows)
            lines.append(f"A\t{action}\t{case['attacker']}\t{case['defender']}\t{flat(case['text'])}\t{show(rows)}")
        tally[action] = {"contexts": a.count, "somebody is reached": reached}
    text = HEADER + "\n".join(lines) + "\n"
    words, types = directed(o), negotiators(o)
    report = {"probe": "tools/event_words_check.py", "source": "civ2.bak, Test of Time 1.1, unpatched",
              "source_sha256": hashlib.sha256(binary).hexdigest(), "evidence": "native probe",
              "routines": {"parser": hex(events.PARSER), "civ lookup": "0x4d1240", "unit lookup": "0x4d139e", "city test": "0x4d39fa",
                           "evaluators": {t: hex(v[0]) for t, v in TRIGGERS.items()}, "dispatcher": hex(events.DISPATCH)},
              "contexts": len(lines), "refused_by_the_parser": len(refused), "refused_examples": refused[:5],
              "seed": a.seed, "tally": tally, "words_that_act": words, "negotiation_types_with_anybody": types, "declaration": " ".join(__doc__.split()),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=1) + "\n")
    print(json.dumps({"tally": tally, "words": words, "types": types, "refused": len(refused), "examples": refused[:5]}, indent=1))


if __name__ == "__main__":
    main()
