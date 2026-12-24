#!/usr/bin/env python3
"""NOSCHISM and the civil war's gate 0x4d38ef(victim) (#799, #16), executed from the unpatched
civ2.bak under Unicorn.

Each context is an Events.txt body written here. The original's own parser 0x4d3e44 reads it into its
own records; then the gate, which the civil war 0x53b99f asks before anything else, is called for a
few victims in a row. After every call: the answer (1: the war goes on), the dispatcher 0x4d3ae8's
calls in order with the ones it refused, the seven treasuries and each record's spent mark.

Run unchanged: the parser with its line reader's comment and blank handling, the civ lookup
0x4d1240, the gate, the dispatcher, ChangeMoney 0x4d1a81 and the C library. Replaced: opening and
closing the file and fgets (the lines are given), the allocator, the civ-name reader 0x47a074 (made-up
names), message boxes and the debug log; DELAY's queue 0x575fbb is recorded, not run.
The vectors hold texts written by this file and numbers only.

  CIVTOT_HOME=... python3 tools/no_schism_check.py --report docs/evidence/no-schism.json \\
      --vectors docs/evidence/no-schism-vectors.txt
"""
import argparse
import hashlib
import json
import os
import random
from pathlib import Path

from map_transit_check import Machine

PARSER, GATE, DISPATCH, MONEY, QUEUE = 0x4D3E44, 0x4D38EF, 0x4D3AE8, 0x4D1A81, 0x575FBB
EVENTS, HEAD, COUNT = 0x5F53B0, 0x5F53B0 + 0x698, 0x5F53B0 + 0x694
NEXT, SPENT, TRIGGER = 0x114, 0x20000000, 0x80
GOLD, CIV, ALIVE, NET, FILE, DEBUG = 0x5F68AA, 3348, 0x60765A, 0x607652, 0x5D56D0, 0x5D78D8
HEAP, NAMES, STREAM = 0x210000, 0x201000, 0x200000
CIVS = ("Raiders", "Reds", "Blues", "Greens", "Old Golds", "Whites", "Blacks", "Greys")
# address -> bytes its caller expects it to pop
SILENT = {0x567D2B: 4, 0x486300: 0, 0x41B190: 0, 0x4D1160: 0, 0x5B3DC0: 0}


class Original(Machine):
    def __init__(self, binary):
        super().__init__(binary)
        self.lines, self.heap, self.log = [], HEAP, []
        for address, pop in SILENT.items():
            self.hook(address, lambda *_, pop=pop: self.back(0, pop))
        self.hook(0x486659, lambda *_: self.back(0))              # the file opens at @BEGINEVENTS
        self.hook(0x5B44A0, lambda *_: self.fgets())
        self.hook(0x47D81B, lambda *_: self.allocate())
        self.hook(0x47A074, lambda *_: self.back(NAMES + 0x40 * self.args(1)[0]))
        self.hook(DISPATCH, lambda *_: self.dispatched())
        self.hook(QUEUE, lambda *_: self.queued())

    def fgets(self):
        buffer, limit, _ = self.args(3)
        if not self.lines:
            return self.back(0)
        line = self.lines.pop(0).encode("latin1") + b"\n\0"
        assert len(line) <= limit
        self.cpu.mem_write(buffer, line)
        return self.back(buffer)

    def allocate(self):
        size = self.args(2)[1] & 0xFFFF
        place, self.heap = self.heap, self.heap + (size + 15 & ~15)
        self.back(place)

    def dispatched(self):
        record = self.args(1)[0]
        word = self.r(record + 4, "<I")
        self.log.append((self.records.index(record), "refused" if word & 0x40 and word & SPENT else "run"))

    def queued(self):
        self.log[-1] = (self.log[-1][0], "queued")
        self.back(0, 4)

    def parse(self, text):
        self.reset()
        self.heap, self.lines, self.records = HEAP, text.split("\n"), []
        self.cpu.mem_write(STREAM, bytes(0x40))
        self.w(FILE, STREAM, "<I")
        for address in (HEAD, COUNT, DEBUG):
            self.w(address, 0)
        self.w(NET, 0, "<B")
        self.w(ALIVE, 0xFE, "<B")
        for i, name in enumerate(CIVS):
            self.cpu.mem_write(NAMES + 0x40 * i, name.encode() + b"\0")
            self.w(GOLD + CIV * i, 1000)
        accepted = self.call(PARSER, 0, 0, this=EVENTS) == 0      # 1 is its failure
        record = self.r(HEAD, "<I")
        while record:
            self.records.append(record)
            record = self.r(record + NEXT, "<I")
        return accepted

    def ask(self, victim):
        self.log = []
        answer = self.call(GATE, victim, this=EVENTS)
        return {"answer": answer, "calls": list(self.log),
                "gold": [self.r(GOLD + CIV * c) for c in range(1, 8)],
                "spent": [int(bool(self.r(p + 4, "<I") & SPENT)) for p in self.records]}


def event(triggers, actions):
    """One @IF block; `triggers` are lists of lines, the second after @AND. The blank line after @ENDIF
    matters: the parser gives an @AND event's first half its actions only when it reads a line there
    that does not start with @ (state 5, 0x4db25e)."""
    return "\n".join(["@IF", *"\n@AND\n".join("\n".join(t) for t in triggers).split("\n"), "@THEN", *actions, "@ENDIF", ""])


def no_schism(who, style="defender="):
    return ["NOSCHISM", style + who]


def money(amount, receiver):
    return ["CHANGEMONEY", f"amount={amount}", f"receiver={receiver}"]


TURN = ["TURN", "turn=9"]


def killed(who):
    """Another trigger that names a defender."""
    return ["UNITKILLED", "unit=ANYUNIT", "attacker=ANYBODY", "defender=" + who]


def named():
    """(name, text, victims)."""
    yield "no event at all", "", (1, 2)
    yield "an event of another trigger", event([TURN], money(5, "Reds")), (1,)
    yield "another trigger that names a defender", event([killed("Reds")], money(5, "Reds")), (1, 2)
    yield "anybody and no action, as the shipped scenarios write it", event([no_schism("anybody ", "DEFENDER=")], []), (1, 4, 7)
    for who in ("Reds", "reds", "Reds ", "Old Golds", "Nobody Here", "ANYBODY", "anyone", "SOMEBODY",
                "EVERYBODY", "TriggerDefender", "TriggerAttacker", "Raiders"):
        yield f"defender={who!r}", event([no_schism(who)], money(50, "Blues")), (0, 1, 2, 4)
    yield "lower-case keywords", event([["noschism", "defender=Reds"]], ["changemoney", "amount=5", "receiver=reds"]), (1, 2)
    yield "a comment after the name", event([no_schism("Reds ; the first")], money(5, "Reds")), (1,)
    yield "a stray line before defender", event([["NOSCHISM", "whom=Reds", "defender=Blues"]], money(5, "Reds")), (1, 2)
    for who in ("Greens", "ANYBODY"):
        for party in ("TriggerDefender", "TriggerAttacker", "TriggerReceiver"):
            yield f"money to {party}, defender {who}", event([no_schism(who)], money(70, party)), (3, 3)
    for who in ("Greens", "ANYBODY"):
        yield f"one-shot, {who}: asked again when spent", event([no_schism(who)], ["JUSTONCE", *money(70, "Reds")]), (3, 3, 4, 3)
    yield "every match runs, in file order", "\n".join([
        event([no_schism("ANYBODY")], money(1, "Reds")), event([no_schism("Blues")], money(2, "Blues")),
        event([TURN], money(4, "Reds")), event([no_schism("ANYBODY")], ["JUSTONCE", *money(8, "Greens")]),
        event([no_schism("Reds")], money(16, "Reds"))]), (1, 2, 5)
    yield "DELAY defers the actions, not the refusal", event([no_schism("ANYBODY")], [*money(9, "Reds"), "DELAY", "delay=3"]), (1, 2)
    for once in ([], ["JUSTONCE"]):
        word = "one-shot" if once else "repeating"
        yield f"@AND, NOSCHISM first, {word}", event([no_schism("Reds"), TURN], [*once, *money(3, "Blues")]), (1, 1, 2)
        yield f"@AND, NOSCHISM second, {word}", event([TURN, no_schism("Reds")], [*once, *money(3, "Blues")]), (1, 1, 2)
        yield f"@AND, NOSCHISM twice, {word}", event([no_schism("Reds"), no_schism("ANYBODY")], [*once, *money(3, "Blues")]), (1, 1, 2)


def reading():
    """How the parser reads doubtful texts: reported, not replayed (tot-kit's reader differs on some)."""
    yield "a space after the equals sign", event([no_schism(" Reds")], money(5, "Reds"))
    yield "no defender line", event([["NOSCHISM"]], money(5, "Reds"))
    yield "an empty defender", event([no_schism("")], money(5, "Reds"))
    yield "NOSCHISM as an action", event([TURN], ["NOSCHISM", "whom=Reds"])
    both = [no_schism("Reds"), TURN]
    yield "@AND, a blank line after @ENDIF", event(both, money(5, "Blues"))
    yield "@AND, @ENDIF directly followed by @IF", event(both, money(5, "Blues")) + event([TURN], money(5, "Blues"))
    yield "a file that ends inside the trigger", "@IF\nNOSCHISM"
    yield "a second defender line", event([["NOSCHISM", "defender=Reds", "defender=Blues"]], money(5, "Reds"))


def generated(rng, count):
    names = [*CIVS[1:], "ANYBODY", "ANYBODY", "anybody ", "Nobody Here", "SOMEBODY"]
    for number in range(count):
        blocks = []
        for _ in range(rng.randint(1, 5)):
            few = names[:3] + names[7:]
            pick = lambda: no_schism(rng.choice(few if rng.random() < 0.7 else names))
            other = lambda: rng.choice((TURN, killed(rng.choice(names))))
            triggers = [pick() if rng.random() < 0.8 else other()]
            if rng.random() < 0.3:
                triggers.append(pick() if rng.random() < 0.6 else other())
            actions = []
            if rng.random() < 0.85:
                actions += money(rng.choice((1, 7, 40, 300, -90, -900, 20000)), rng.choice(
                    (*CIVS[1:4], "TriggerDefender", "TriggerAttacker", "TriggerReceiver")))
            if rng.random() < 0.4:
                actions = ["JUSTONCE", *actions] if rng.random() < 0.5 else [*actions, "JUSTONCE"]
            if rng.random() < 0.15:
                actions += ["DELAY", "delay=%d" % rng.randint(1, 4)]
            blocks.append(event(triggers, actions))
        yield f"generated {number}", "\n".join(blocks), tuple(rng.randint(1, 4) for _ in range(rng.randint(1, 5)))


def encode(text, victims, results):
    out = []
    for victim, r in zip(victims, results):
        calls = ",".join(f"{i}{word[0]}" for i, word in r["calls"]) or "-"       # run, refused -> R, queued
        out.append(f"{victim}>{r['answer']}:{calls}:{','.join(map(str, r['gold']))}:"
                   f"{''.join(map(str, r['spent'])) or '-'}")
    return text.replace("\n", "|") + "\t" + " ".join(out)


HEADER = ("# event text (| ends a line) <tab> victim>answer:dispatched records (r run, x refused as spent, q queued by "
          "DELAY):gold of civs 1..7:spent marks. An @AND event is two records\n")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=1500)
    p.add_argument("--seed", type=int, default=799)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, lines, shown = Original(binary), [], []
    tally = {"gate calls": 0, "war prevented": 0, "war allowed": 0, "prevented with every match spent": 0,
             "records dispatched": 0, "refused as spent": 0, "queued by DELAY": 0}
    for name, text, victims in [*named(), *generated(random.Random(a.seed), a.count)]:
        assert o.parse(text), name
        results = [o.ask(v) for v in victims]
        for r in results:
            words = [w for _, w in r["calls"]]
            tally["gate calls"] += 1
            tally["war prevented" if r["answer"] == 0 else "war allowed"] += 1
            tally["prevented with every match spent"] += r["answer"] == 0 and set(words) == {"refused"}
            tally["records dispatched"] += len(words)
            tally["refused as spent"] += words.count("refused")
            tally["queued by DELAY"] += words.count("queued")
        lines.append(encode(text, victims, [{**r, "calls": [(i, {"refused": "x"}.get(w, w)) for i, w in r["calls"]]}
                                            for r in results]))
        if not name.startswith("generated"):
            shown.append({"case": name, "answers": {f"{i}: victim {v}": r["answer"] for i, (v, r) in
                                                    enumerate(zip(victims, results))}})
    parsing = []
    for name, text in reading():
        accepted = o.parse(text)
        parsing.append({"case": name, "accepted": accepted,
                        "records": [{"trigger": hex(o.r(r)), "action_word": hex(o.r(r + 4, "<I")), "defender": o.r(r + 0x20)} for r in o.records],
                        "answer_for_reds": o.ask(1)["answer"]})
    text = HEADER + "\n".join(lines) + "\n"
    report = {"probe": "tools/no_schism_check.py", "source": "civ2.bak, Test of Time 1.1, unpatched",
              "source_sha256": hashlib.sha256(binary).hexdigest(), "evidence": "native probe",
              "routines": {"parser": hex(PARSER), "gate": hex(GATE), "dispatcher": hex(DISPATCH),
                           "civ lookup": "0x4d1240", "only caller of the gate": "0x53b9b4 in the civil war 0x53b99f"},
              "trigger_code": hex(TRIGGER), "contexts": len(lines), "seed": a.seed, "tally": tally,
              "named_cases": shown, "parser_cases": parsing,
              "replaced": ["file open, close and fgets", "the allocator", "the civ-name reader 0x47a074",
                           "message boxes and the debug log", "DELAY's queue 0x575fbb (recorded)"],
              "not_tested": ["actions other than ChangeMoney", "what the game does with a file the parser refuses",
                             "network games", "a running game"],
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=1) + "\n")
    print(json.dumps({"tally": tally, "named": shown, "parser": parsing}, indent=0))


if __name__ == "__main__":
    main()
